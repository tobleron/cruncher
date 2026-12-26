fn main() {
    let config = llm::Config::from_environment();
    println!("resolved model: {}", config.model);
}
