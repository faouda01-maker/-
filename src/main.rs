use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Plugin {
    name: String,
    version: String,
    enabled: bool,
}

fn main() {
    println!("================================");
    println!("          ZCord v0.1.0");
    println!("================================");

    let plugins: Vec<Plugin> = vec![
        Plugin {
            name: "Example Plugin".to_string(),
            version: "1.0.0".to_string(),
            enabled: true,
        },
    ];

    println!("Plugin Manager initialized!");

    for plugin in plugins {
        println!(
            "Plugin: {} | Version: {} | Enabled: {}",
            plugin.name,
            plugin.version,
            plugin.enabled
        );
    }

    println!("ZCord Core is running!");
}
