use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use askama::Template;
use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use serde::Deserialize;
use tokio::sync::RwLock;

const REFRESH: Duration = Duration::from_secs(30);
const WEATHER_REFRESH: Duration = Duration::from_secs(15 * 60);
const TZ_OFFSET_SECS: i64 = -4 * 3600; // Manaus, sem horário de verão

#[derive(Deserialize, Clone)]
struct Config {
    title: String,
    listen: String,
    prometheus: String,
    alertmanager: String,
    hosts: Vec<String>,
    weather: Option<WeatherCfg>,
    groups: Vec<GroupCfg>,
}

#[derive(Deserialize, Clone)]
struct WeatherCfg {
    label: String,
    latitude: f64,
    longitude: f64,
}

#[derive(Deserialize, Clone)]
struct GroupCfg {
    name: String,
    links: Vec<LinkCfg>,
}

#[derive(Deserialize, Clone)]
struct LinkCfg {
    name: String,
    href: String,
    description: Option<String>,
    check: Option<String>,
}

#[derive(Clone)]
struct LinkView {
    name: String,
    initial: String,
    href: String,
    description: String,
    status: &'static str, // "up" | "down" | "none"
    latency: String,
}

#[derive(Clone)]
struct GroupView {
    name: String,
    links: Vec<LinkView>,
}

#[derive(Clone)]
struct Metric {
    label: &'static str,
    value: String,
    level: &'static str, // "ok" | "warn" | "bad" | "none"
}

#[derive(Clone)]
struct HostView {
    name: String,
    metrics: Vec<Metric>,
}

#[derive(Clone)]
struct AlertView {
    name: String,
    summary: String,
}

#[derive(Clone, Default)]
struct Snapshot {
    groups: Vec<GroupView>,
    clima: Vec<Metric>,
    pihole: Vec<Metric>,
    hosts: Vec<HostView>,
    alerts: Vec<AlertView>,
    weather: String,
    updated: String,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate<'a> {
    title: &'a str,
    s: &'a Snapshot,
}

struct App {
    cfg: Config,
    http: reqwest::Client,
    snapshot: RwLock<Snapshot>,
    weather: RwLock<(Option<Instant>, String)>,
}

#[tokio::main]
async fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "/config.toml".into());
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("lendo {path}: {e}"));
    let cfg: Config = toml::from_str(&raw).unwrap_or_else(|e| panic!("config inválida: {e}"));

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .user_agent("painel-casa/0.1")
        .build()
        .expect("http client");

    let app = Arc::new(App {
        cfg: cfg.clone(),
        http,
        snapshot: RwLock::new(Snapshot::default()),
        weather: RwLock::new((None, String::new())),
    });

    refresh(&app).await;
    let bg = app.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(REFRESH);
        tick.tick().await;
        loop {
            tick.tick().await;
            refresh(&bg).await;
        }
    });

    let router = Router::new()
        .route("/", get(index))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(app);

    let listener = tokio::net::TcpListener::bind(&cfg.listen)
        .await
        .unwrap_or_else(|e| panic!("bind {}: {e}", cfg.listen));
    println!("painel ouvindo em {}", cfg.listen);
    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server");
}

async fn index(State(app): State<Arc<App>>) -> impl IntoResponse {
    let s = app.snapshot.read().await;
    match (IndexTemplate { title: &app.cfg.title, s: &s }).render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("template: {e}")).into_response(),
    }
}

async fn refresh(app: &App) {
    let (groups, clima, pihole, hosts, alerts, weather) = tokio::join!(
        check_links(app),
        clima(app),
        pihole(app),
        hosts(app),
        alerts(app),
        weather(app),
    );
    *app.snapshot.write().await = Snapshot {
        groups,
        clima,
        pihole,
        hosts,
        alerts,
        weather,
        updated: clock_now(),
    };
}

async fn check_links(app: &App) -> Vec<GroupView> {
    let mut out = Vec::new();
    for g in &app.cfg.groups {
        let checks = futures::future::join_all(g.links.iter().map(|l| async move {
            match &l.check {
                None => ("none", String::new()),
                Some(url) => {
                    let start = Instant::now();
                    match app.http.get(url).send().await {
                        Ok(r) if r.status().as_u16() < 500 => {
                            ("up", format!("{} ms", start.elapsed().as_millis()))
                        }
                        _ => ("down", "fora".into()),
                    }
                }
            }
        }))
        .await;
        let links = g
            .links
            .iter()
            .zip(checks)
            .map(|(l, (status, latency))| LinkView {
                name: l.name.clone(),
                initial: l.name.chars().next().unwrap_or('?').to_uppercase().to_string(),
                href: l.href.clone(),
                description: l.description.clone().unwrap_or_default(),
                status,
                latency,
            })
            .collect();
        out.push(GroupView { name: g.name.clone(), links });
    }
    out
}

/// Executa uma consulta instantânea e devolve {valor do rótulo `by` -> valor}.
async fn prom(app: &App, query: &str, by: &str) -> HashMap<String, f64> {
    #[derive(Deserialize)]
    struct Resp {
        data: Data,
    }
    #[derive(Deserialize)]
    struct Data {
        result: Vec<Series>,
    }
    #[derive(Deserialize)]
    struct Series {
        metric: HashMap<String, String>,
        value: (f64, String),
    }
    let url = format!("{}/api/v1/query", app.cfg.prometheus);
    let Ok(resp) = app.http.get(url).query(&[("query", query)]).send().await else {
        return HashMap::new();
    };
    let Ok(body) = resp.json::<Resp>().await else {
        return HashMap::new();
    };
    body.data
        .result
        .into_iter()
        .filter_map(|s| {
            let v = s.value.1.parse::<f64>().ok()?;
            Some((s.metric.get(by).cloned().unwrap_or_default(), v))
        })
        .collect()
}

async fn prom1(app: &App, query: &str) -> Option<f64> {
    prom(app, query, "").await.into_values().next()
}

async fn clima(app: &App) -> Vec<Metric> {
    let (sala, umid, serv, pres, bat) = tokio::join!(
        prom1(app, r#"casa_temperatura_celsius{sensor="sala/xiaomi"}"#),
        prom1(app, "casa_umidade_percent"),
        prom1(app, r#"casa_temperatura_celsius{sensor="sala/bme280"}"#),
        prom1(app, "casa_pressao_hpa"),
        prom1(app, "casa_bateria_percent"),
    );
    vec![
        Metric { label: "Sala", value: fmt(sala, 1, " °C"), level: lvl_hi(sala, 29.0, 33.0) },
        Metric { label: "Umidade", value: fmt(umid, 0, " %"), level: lvl_hi(umid, 70.0, 80.0) },
        Metric { label: "Servidores", value: fmt(serv, 1, " °C"), level: lvl_hi(serv, 30.0, 35.0) },
        Metric { label: "Pressão", value: fmt(pres, 0, " hPa"), level: lvl_none(pres) },
        Metric { label: "Bateria Xiaomi", value: fmt(bat, 0, " %"), level: lvl_lo(bat, 30.0, 15.0) },
    ]
}

async fn pihole(app: &App) -> Vec<Metric> {
    let (q, b, p, d) = tokio::join!(
        prom1(app, "pihole_dns_queries_today"),
        prom1(app, "pihole_ads_blocked_today"),
        prom1(app, "pihole_ads_percentage_today"),
        prom1(app, "pihole_domains_being_blocked"),
    );
    vec![
        Metric { label: "Consultas hoje", value: thousands(q), level: lvl_none(q) },
        Metric { label: "Bloqueadas", value: thousands(b), level: lvl_none(b) },
        Metric { label: "% bloqueado", value: fmt(p, 1, " %"), level: lvl_none(p) },
        Metric { label: "Domínios na lista", value: thousands(d), level: lvl_lo(d, 800_000.0, 500_000.0) },
    ]
}

async fn hosts(app: &App) -> Vec<HostView> {
    let (cpu, ram, disk, temp, up) = tokio::join!(
        prom(app, r#"100 - avg by (host) (rate(node_cpu_seconds_total{mode="idle"}[5m])) * 100"#, "host"),
        prom(app, "100 * (1 - node_memory_MemAvailable_bytes / node_memory_MemTotal_bytes)", "host"),
        prom(app, r#"100 * (1 - node_filesystem_avail_bytes{mountpoint="/"} / node_filesystem_size_bytes{mountpoint="/"})"#, "host"),
        prom(app, "max by (host) (node_hwmon_temp_celsius)", "host"),
        prom(app, "node_time_seconds - node_boot_time_seconds", "host"),
    );
    app.cfg
        .hosts
        .iter()
        .map(|h| {
            let g = |m: &HashMap<String, f64>| m.get(h).copied();
            HostView {
                name: h.clone(),
                metrics: vec![
                    Metric { label: "CPU", value: fmt(g(&cpu), 0, " %"), level: lvl_hi(g(&cpu), 70.0, 90.0) },
                    Metric { label: "RAM", value: fmt(g(&ram), 0, " %"), level: lvl_hi(g(&ram), 80.0, 92.0) },
                    Metric { label: "Disco /", value: fmt(g(&disk), 0, " %"), level: lvl_hi(g(&disk), 80.0, 90.0) },
                    Metric { label: "Temp.", value: fmt(g(&temp), 0, " °C"), level: lvl_hi(g(&temp), 70.0, 80.0) },
                    Metric { label: "Ligado há", value: uptime(g(&up)), level: lvl_none(g(&up)) },
                ],
            }
        })
        .collect()
}

async fn alerts(app: &App) -> Vec<AlertView> {
    #[derive(Deserialize)]
    struct Alert {
        labels: HashMap<String, String>,
        #[serde(default)]
        annotations: HashMap<String, String>,
    }
    let url = format!(
        "{}/api/v2/alerts?active=true&silenced=false&inhibited=false",
        app.cfg.alertmanager
    );
    let Ok(resp) = app.http.get(url).send().await else {
        return vec![AlertView { name: "Alertmanager".into(), summary: "sem resposta".into() }];
    };
    let list: Vec<Alert> = resp.json().await.unwrap_or_default();
    list.into_iter()
        .filter_map(|a| {
            let name = a.labels.get("alertname")?.clone();
            (name != "Watchdog").then(|| AlertView {
                summary: a.annotations.get("summary").cloned().unwrap_or_default(),
                name,
            })
        })
        .collect()
}

async fn weather(app: &App) -> String {
    let Some(w) = &app.cfg.weather else { return String::new() };
    {
        let cache = app.weather.read().await;
        if let (Some(at), text) = &*cache {
            if at.elapsed() < WEATHER_REFRESH {
                return text.clone();
            }
        }
    }
    #[derive(Deserialize)]
    struct Resp {
        current: Current,
    }
    #[derive(Deserialize)]
    struct Current {
        temperature_2m: f64,
        relative_humidity_2m: f64,
        weather_code: u8,
    }
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,relative_humidity_2m,weather_code",
        w.latitude, w.longitude
    );
    let text = match app.http.get(url).send().await {
        Ok(r) => match r.json::<Resp>().await {
            Ok(b) => format!(
                "{} · {} · {} · umidade {}",
                w.label,
                fmt(Some(b.current.temperature_2m), 1, " °C"),
                weather_text(b.current.weather_code),
                fmt(Some(b.current.relative_humidity_2m), 0, " %")
            ),
            Err(_) => return app.weather.read().await.1.clone(),
        },
        Err(_) => return app.weather.read().await.1.clone(),
    };
    *app.weather.write().await = (Some(Instant::now()), text.clone());
    text
}

fn weather_text(code: u8) -> &'static str {
    match code {
        0 => "céu limpo",
        1 | 2 => "parcialmente nublado",
        3 => "nublado",
        45 | 48 => "neblina",
        51..=57 => "garoa",
        61..=67 | 80..=82 => "chuva",
        95..=99 => "trovoadas",
        _ => "—",
    }
}

fn fmt(v: Option<f64>, decimals: usize, suffix: &str) -> String {
    match v {
        Some(v) if v.is_finite() => format!("{v:.decimals$}{suffix}").replace('.', ","),
        _ => "—".into(),
    }
}

fn thousands(v: Option<f64>) -> String {
    let Some(v) = v.filter(|v| v.is_finite()) else { return "—".into() };
    let digits = format!("{}", v.round() as i64);
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

fn uptime(v: Option<f64>) -> String {
    let Some(s) = v else { return "—".into() };
    let d = (s / 86_400.0) as u64;
    let h = ((s % 86_400.0) / 3600.0) as u64;
    if d > 0 { format!("{d} d {h} h") } else { format!("{h} h") }
}

fn lvl_hi(v: Option<f64>, warn: f64, bad: f64) -> &'static str {
    match v {
        None => "none",
        Some(v) if v >= bad => "bad",
        Some(v) if v >= warn => "warn",
        _ => "ok",
    }
}

fn lvl_lo(v: Option<f64>, warn: f64, bad: f64) -> &'static str {
    match v {
        None => "none",
        Some(v) if v <= bad => "bad",
        Some(v) if v <= warn => "warn",
        _ => "ok",
    }
}

fn lvl_none(v: Option<f64>) -> &'static str {
    if v.is_some() { "ok" } else { "none" }
}

fn clock_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
        + TZ_OFFSET_SECS;
    let day = secs.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", day / 3600, (day % 3600) / 60, day % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_pt_br() {
        assert_eq!(fmt(Some(27.62), 1, " °C"), "27,6 °C");
        assert_eq!(fmt(None, 1, " °C"), "—");
        assert_eq!(thousands(Some(1_247_170.0)), "1.247.170");
        assert_eq!(thousands(Some(999.0)), "999");
        assert_eq!(uptime(Some(5.0 * 86_400.0 + 4.0 * 3600.0)), "5 d 4 h");
    }

    #[test]
    fn levels() {
        assert_eq!(lvl_hi(Some(36.0), 30.0, 35.0), "bad");
        assert_eq!(lvl_hi(Some(31.0), 30.0, 35.0), "warn");
        assert_eq!(lvl_lo(Some(10.0), 30.0, 15.0), "bad");
        assert_eq!(lvl_hi(None, 1.0, 2.0), "none");
    }
}
