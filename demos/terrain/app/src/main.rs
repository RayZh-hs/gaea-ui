#![forbid(unsafe_code)]
//! Native desktop host and deterministic offscreen/control entry points.
use gaea_core::{Session, TerrainEngine};
use gaea_demo::GaeaApp;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::mpsc,
    time::Duration,
};

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|x| x == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}
fn read_text(path: &str) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > 5 * 1024 * 1024 {
        return Err("Project/script exceeds 5 MiB".into());
    }
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}
fn script(value: Option<String>) -> Result<Vec<(String, Value)>, String> {
    match value {
        Some(text) => serde_json::from_str(if text.trim_start().starts_with('[') {
            &text
        } else {
            return serde_json::from_str(&read_text(&text)?).map_err(|e| e.to_string());
        })
        .map_err(|e| e.to_string()),
        None => Ok(Vec::new()),
    }
}
fn dimensions(value: Option<String>) -> Result<(f32, f32), String> {
    let text = value.unwrap_or_else(|| "1600x900".into());
    let (w, h) = text.split_once('x').ok_or("Size must be WIDTHxHEIGHT")?;
    let w: f32 = w.parse().map_err(|_| "Invalid width")?;
    let h: f32 = h.parse().map_err(|_| "Invalid height")?;
    if !w.is_finite()
        || !h.is_finite()
        || !(640.0..=8192.0).contains(&w)
        || !(480.0..=8192.0).contains(&h)
    {
        return Err("Size outside 640×480 to 8192×8192".into());
    }
    Ok((w, h))
}
fn main() {
    if let Err(error) = run() {
        eprintln!("Gaea Node System: {error}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "Gaea Node System — native Rust graph editor\n\n  cargo run -p gaea-ui-demo -- [--open project.gns.json]\n  --snapshot out.png [--size 1600x900] [--scale 1] [--script commands.json]\n  --control 127.0.0.1:PORT     JSON-lines control channel\n  --headless --script commands.json [--out project.gns.json]\n  --list-commands              Print the command registry\n\nScripts are arrays of [command, parameters] pairs. --snapshot uses the same egui/wgpu UI without creating a window."
        );
        return Ok(());
    }
    if args.iter().any(|a| a == "--list-commands") {
        println!(
            "{}",
            serde_json::to_string_pretty(&gaea_core::COMMANDS).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    let commands = script(arg(&args, "--script"))?;
    let open = arg(&args, "--open");
    if args.iter().any(|a| a == "--headless") {
        let mut session = Session::new();
        if let Some(path) = &open {
            session.execute("project.open", json!({"json":read_text(path)?}))?;
        }
        for (method, params) in commands {
            let result = session.execute(&method, params)?;
            println!("{}", json!({"method":method,"ok":true,"result":result}));
        }
        if let Some(path) = arg(&args, "--out") {
            std::fs::write(
                path,
                serde_json::to_vec_pretty(&session.project).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    let (w, h) = dimensions(arg(&args, "--size"))?;
    if let Some(out) = arg(&args, "--snapshot") {
        let scale: f32 = arg(&args, "--scale")
            .map(|x| x.parse())
            .transpose()
            .map_err(|_| "Invalid scale")?
            .unwrap_or(1.0);
        if !scale.is_finite() || !(0.5..=4.0).contains(&scale) {
            return Err("Scale must be 0.5–4".into());
        }
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(w, h))
            .with_pixels_per_point(scale)
            .with_max_steps(64)
            .wgpu()
            .build_eframe(|cc| {
                GaeaApp::setup(&cc.egui_ctx);
                GaeaApp::new()
            });
        if let Some(path) = open {
            harness
                .state_mut()
                .dispatch("project.open", json!({"json":read_text(&path)?}))?;
        }
        harness.run_steps(4);
        for (method, params) in commands {
            harness.state_mut().dispatch(&method, params)?;
            harness.run_steps(4);
        }
        for _ in 0..16 {
            harness.step();
            std::thread::sleep(Duration::from_millis(10));
        }
        let image = harness.render().map_err(|e| e.to_string())?;
        image.save(&out).map_err(|e| e.to_string())?;
        println!(
            "{}",
            json!({"ok":true,"path":out,"width":image.width(),"height":image.height(),"ui":harness.state().inspect()})
        );
        return Ok(());
    }
    let control = arg(&args, "--control");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Gaea Node System")
            .with_inner_size([w, h])
            .with_min_inner_size([800.0, 600.0])
            .with_decorations(false),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "Gaea Node System",
        options,
        Box::new(move |cc| {
            GaeaApp::setup(&cc.egui_ctx);
            let (tx, rx) = mpsc::channel();
            if let Some(address) = control {
                start_control(&address, tx, cc.egui_ctx.clone()).map_err(std::io::Error::other)?;
            }
            let mut app = NativeApp {
                inner: GaeaApp::new(),
                requests: rx,
                screenshot: None,
            };
            if let Some(path) = &open {
                app.inner
                    .dispatch("project.open", json!({"json":read_text(path)?}))
                    .map_err(std::io::Error::other)?;
            }
            for (method, params) in commands {
                app.inner
                    .dispatch(&method, params)
                    .map_err(std::io::Error::other)?;
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())
}
struct Request {
    message: Value,
    reply: mpsc::Sender<Value>,
}
struct NativeApp {
    inner: GaeaApp,
    requests: mpsc::Receiver<Request>,
    screenshot: Option<(String, Value, mpsc::Sender<Value>)>,
}
impl NativeApp {
    fn handle(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|i| i.raw.events.clone());
        for event in events {
            if let egui::Event::Screenshot { image, .. } = event
                && let Some((path, id, reply)) = self.screenshot.take()
            {
                let rgba: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                let result = image::save_buffer(
                    Path::new(&path),
                    &rgba,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                )
                .map(|_| json!({"path":path}))
                .map_err(|e| e.to_string());
                let _ = reply.send(response(id, result));
            }
        }
        while let Ok(request) = self.requests.try_recv() {
            let id = request.message.get("id").cloned().unwrap_or(Value::Null);
            let method = request
                .message
                .get("method")
                .and_then(Value::as_str)
                .unwrap_or("");
            let params = request
                .message
                .get("params")
                .cloned()
                .unwrap_or_else(|| json!({}));
            if method == "ui.screenshot" {
                let Some(path) = params.get("path").and_then(Value::as_str) else {
                    let _ = request
                        .reply
                        .send(response(id, Err("Missing screenshot path".into())));
                    continue;
                };
                if self.screenshot.is_some() {
                    let _ = request
                        .reply
                        .send(response(id, Err("A screenshot is pending".into())));
                    continue;
                }
                self.screenshot = Some((path.into(), id, request.reply));
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
                continue;
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.dispatch(method, params)
            }))
            .unwrap_or_else(|_| {
                Err("Command failed unexpectedly; the application remains open".into())
            });
            let _ = request.reply.send(response(id, result));
        }
    }
    fn dispatch(&mut self, method: &str, mut params: Value) -> Result<Value, String> {
        if method == "project.open"
            && let Some(path) = params.get("path").and_then(Value::as_str)
        {
            params = json!({"json":read_text(path)?});
        }
        if method == "project.save"
            && let Some(path) = params.get("path").and_then(Value::as_str)
        {
            let bytes = serde_json::to_vec_pretty(&self.inner.session.project)
                .map_err(|e| e.to_string())?;
            std::fs::write(path, bytes).map_err(|e| e.to_string())?;
            return Ok(json!({"path":path}));
        }
        if method == "terrain.export" {
            let project = &self.inner.session.project;
            let id = params
                .get("id")
                .and_then(Value::as_u64)
                .or(project.preview)
                .ok_or("Select a preview node")?;
            let port = params.get("port").and_then(Value::as_str).unwrap_or("Out");
            let path = params
                .get("path")
                .and_then(Value::as_str)
                .ok_or("Missing export path")?;
            let field = TerrainEngine::default().evaluate(project, id, port)?.field;
            let bytes = if path.ends_with(".pgm") {
                gaea_core::encode_pgm16(&field)?
            } else {
                gaea_core::encode_raw16(&field)?
            };
            std::fs::write(path, bytes).map_err(|e| e.to_string())?;
            return Ok(json!({"path":path,"width":field.width,"height":field.height}));
        }
        self.inner.dispatch(method, params)
    }
}
impl eframe::App for NativeApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.handle(ui.ctx());
        eframe::App::ui(&mut self.inner, ui, frame);
    }
}
fn response(id: Value, result: Result<Value, String>) -> Value {
    match result {
        Ok(value) => json!({"id":id,"ok":true,"result":value}),
        Err(error) => json!({"id":id,"ok":false,"error":error}),
    }
}
fn start_control(
    address: &str,
    tx: mpsc::Sender<Request>,
    ctx: egui::Context,
) -> Result<(), String> {
    let listener = TcpListener::bind(address).map_err(|e| e.to_string())?;
    let bound = listener.local_addr().map_err(|e| e.to_string())?;
    if !bound.ip().is_loopback() {
        return Err("The control channel must bind a loopback address".into());
    }
    eprintln!("Gaea control: {bound}");
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let tx = tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = serve(stream, tx, ctx);
            });
        }
    });
    Ok(())
}
fn serve(stream: TcpStream, tx: mpsc::Sender<Request>, ctx: egui::Context) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    let mut writer = stream.try_clone().map_err(|e| e.to_string())?;
    let reader = BufReader::new(stream);
    for line in reader.lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.len() > 5 * 1024 * 1024 {
            return Err("Control request exceeds 5 MiB".into());
        }
        let message: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        let (reply, rx) = mpsc::channel();
        tx.send(Request { message, reply })
            .map_err(|e| e.to_string())?;
        ctx.request_repaint();
        let result = rx
            .recv_timeout(Duration::from_secs(30))
            .map_err(|e| e.to_string())?;
        writeln!(writer, "{result}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dimensions_reject_non_finite_and_unbounded_captures() {
        assert!(dimensions(Some("NaNx900".into())).is_err());
        assert!(dimensions(Some("99999x900".into())).is_err());
        assert!(dimensions(Some("0x0".into())).is_err());
        assert_eq!(
            dimensions(Some("2048x1117".into())).ok(),
            Some((2048.0, 1117.0))
        );
    }
    #[test]
    fn script_errors_are_reported_before_a_window_is_created() {
        assert!(script(Some("[1,2,3]".into())).is_err());
        assert!(script(Some("/missing/commands.json".into())).is_err());
        assert_eq!(
            script(Some("[[\"project.new\",{\"name\":\"ridge\"}]]".into()))
                .map(|s| s.len())
                .ok(),
            Some(1)
        );
    }
    #[test]
    fn control_failure_keeps_the_request_identity() {
        let result = response(json!(27), Err("cycle rejected".into()));
        assert_eq!(result["id"], 27);
        assert_eq!(result["ok"], false);
        assert_eq!(result["error"], "cycle rejected");
    }
}
