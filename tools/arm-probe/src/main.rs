fn main() {
    println!("arm-probe ok");
    println!("arch={}", std::env::consts::ARCH);
    println!("os={}", std::env::consts::OS);
    if let Ok(path) = std::env::current_exe() {
        println!("exe={}", path.display());
    }
}
