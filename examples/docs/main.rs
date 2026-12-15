//! Документация и игровые примеры без внешних HTTP-ресурсов.
mod levels;

use kinet2d::gui::EditorServer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let port = match args.next().as_deref() {
        None => 7879,
        Some("--port") => args.next().ok_or("Укажите порт")?.parse()?,
        _ => return Err("docs [--port 7879]".into()),
    };
    if args.next().is_some() {
        return Err("Лишний аргумент".into());
    }
    let html = include_str!("../../docs/site/index.html")
        .replace("/*STYLE*/", include_str!("../../docs/site/style.css"))
        .replace(
            "<!--CHAPTERS-->",
            include_str!("../../docs/site/chapters.html"),
        )
        .replace("/*LEVELS*/", &levels::export()?)
        .replace("/*ART*/", include_str!("../../docs/site/art.js"))
        .replace("/*PLAY*/", include_str!("../../docs/site/play.js"))
        .replace("/*NAV*/", include_str!("../../docs/site/nav.js"));
    let server = EditorServer::from_html(port, html)?;
    println!(
        "Kinet2D · http://{}/ · Ctrl+C для остановки",
        server.address()?
    );
    server.run()?;
    Ok(())
}
