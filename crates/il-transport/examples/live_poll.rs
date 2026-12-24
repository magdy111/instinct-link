//! A read-only check against the real API: proves TLS, the client and the parsing work from this
//! machine, without a token, without writing anything anywhere.
//!
//!     cargo run -p il-transport --example live_poll -- zed-industries zed

use il_transport::github::GitHub;
use il_transport::Repo;

fn main() {
    let mut args = std::env::args().skip(1);
    let owner = args.next().unwrap_or_else(|| "zed-industries".to_string());
    let name = args.next().unwrap_or_else(|| "zed".to_string());

    let github = GitHub::new(Repo::new(owner.clone(), name.clone()), String::new());
    match github.get_json(&format!("/repos/{owner}/{name}")) {
        Ok(value) => println!(
            "read {owner}/{name}: open issues = {}",
            value["open_issues_count"].as_u64().unwrap_or(0)
        ),
        Err(error) => {
            println!("failed: {error}");
            std::process::exit(1);
        }
    }
}
