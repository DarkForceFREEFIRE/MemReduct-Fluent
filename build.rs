fn main() {
    println!("cargo:rerun-if-env-changed=SELF_CONTAINED");

    if std::env::var_os("SELF_CONTAINED").is_some() {
        windows_reactor_setup::as_self_contained();
    }
}