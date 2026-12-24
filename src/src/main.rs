mod plugin;
mod manager;

use plugin::Plugin;
use manager::PluginManager;

fn main() {
    println!("================================");
    println!("          ZCord v0.1.0");
    println!("================================");

    let mut manager = PluginManager::new();

    let plugin = Plugin::new(
        "Example Plugin",
        "1.0.0",
        "First ZCord test plugin",
    );

    manager.add_plugin(plugin);

    println!("Plugin Manager initialized!");
    println!("Total plugins: {}", manager.count());

    for plugin in manager.list_plugins() {
        println!("Name: {}", plugin.name);
        println!("Version: {}", plugin.version);
        println!("Description: {}", plugin.description);
        println!("Enabled: {}", plugin.enabled);
        println!("Compatible: {}", plugin.compatible);
    }

    println!("ZCord Core initialized successfully!");
}
