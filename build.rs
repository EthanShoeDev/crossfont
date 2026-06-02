fn main() {
    println!("cargo:rustc-check-cfg=cfg(crossfont_fontconfig)");
    println!("cargo:rustc-check-cfg=cfg(ft_set_default_properties_available)");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // The FreeType backend uses Fontconfig for font discovery + fallback, which
    // only exists on desktop unix. On Android/iOS (and macOS/Windows, which use
    // their own backends) we use a Fontconfig-free FreeType path that loads fonts
    // by direct file path. (fressh fork)
    let desktop_unix = !matches!(target_os.as_str(), "macos" | "ios" | "android" | "windows");
    if !desktop_unix {
        return;
    }

    println!("cargo:rustc-cfg=crossfont_fontconfig");

    // This libtool version maps to FreeType version 2.8.0, so we can use
    // `FT_Set_Default_Properties`.
    if pkg_config::Config::new().atleast_version("20.0.14").probe("freetype2").is_ok() {
        println!("cargo:rustc-cfg=ft_set_default_properties_available")
    }
}
