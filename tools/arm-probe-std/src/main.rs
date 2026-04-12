fn main() {
    println!("arm-probe-std ok");
    println!("arch={}", std::env::consts::ARCH);
    println!("os={}", std::env::consts::OS);
    println!("temp={}", std::env::temp_dir().display());
}
