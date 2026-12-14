// Windows'ta oturumcu.exe'ye ikon ve sürüm bilgisi gömer. Diğer platformlarda bir şey yapmaz.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "oturumcu");
    res.set("FileDescription", "oturumcu — Claude Code session browser");
    // Kaynak derleyicisi (rc.exe / windres) yoksa ikon olmadan devam et.
    if let Err(e) = res.compile() {
        println!("cargo:warning=icon not embedded: {e}");
    }
}
