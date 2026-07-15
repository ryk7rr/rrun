// rrun; config.rs

// -- apps ---

pub struct App {
    pub name: &'static str,
    pub command: &'static str,
}

pub fn apps() -> Vec<App> {
    vec![
        App {
            name: "firefox",
            command: "firefox"
        },
        App {
            name: "kitty",
            command: "kitty"
        },
        App {
            name: "nvim",
            command: "kitty -e nvim"
        },
        App {
            name: "superfile",
            command: "kitty -e spf"
        },
    ]
}
