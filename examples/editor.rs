use kinet2d::{
    gui,
    platform::{Native, Platform},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = Native::default();
    let map = match std::env::args().nth(1) {
        Some(path) => std::str::from_utf8(&host.read(&path)?)?.parse()?,
        None => gui::demo(),
    };
    host.write("kinet2d-editor.html", gui::html(&map).as_bytes())?;
    println!("Откройте kinet2d-editor.html в браузере. Для экспорта нажмите «Сохранить».");
    Ok(())
}
