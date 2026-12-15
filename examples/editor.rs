use kinet2d::{
    gui::{self, EditorServer},
    platform::{Native, Platform},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = Native::default();
    let mut args = std::env::args().skip(1);
    let mut serve = false;
    let mut port = None;
    let mut path = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--serve" => serve = true,
            "--port" => port = Some(args.next().ok_or("Укажите порт")?.parse::<u16>()?),
            "--help" | "-h" => {
                println!("editor [--serve [--port 7878]] [map.k2m]");
                return Ok(());
            }
            _ if arg.starts_with('-') || path.is_some() => {
                return Err("Ожидается editor [--serve [--port 7878]] [map.k2m]".into())
            }
            _ => path = Some(arg),
        }
    }
    if !serve && port.is_some() {
        return Err("--port требует --serve".into());
    }
    let map = match path {
        Some(path) => std::str::from_utf8(&host.read(&path)?)?.parse()?,
        None => gui::demo(),
    };
    if serve {
        let server = EditorServer::bind(port.unwrap_or(7878), &map)?;
        println!(
            "Редактор карт http://{}/ · Остановка Ctrl+C",
            server.address()?
        );
        server.run()?;
    } else {
        host.write("kinet2d-editor.html", gui::html(&map).as_bytes())?;
        println!("Откройте kinet2d-editor.html в браузере. Для экспорта нажмите «Сохранить».");
    }
    Ok(())
}
