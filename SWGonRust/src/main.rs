use dioxus::desktop::{Config, WindowBuilder};
use dioxus::prelude::*;
use arboard::Clipboard;
use clipboard_master::{CallbackResult, ClipboardHandler, Master};
use std::io;
use url::Url;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    let windows = cfg!(target_os = "windows");

    dioxus::LaunchBuilder::new()
        .with_cfg(
            Config::new().with_window(
                WindowBuilder::new()
                    .with_title("Steam Workshop Guide")
                    .with_decorations(!windows)
                    .with_resizable(false)
                    .with_maximizable(false)
                    .with_inner_size(dioxus::desktop::LogicalSize::new(500, 335)),
            )
            .with_menu(None),
        )
        .launch(App);
}

fn steam_openurl(link: &str) -> Option<String> {
    let url = Url::parse(link.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    if !matches!(url.domain(), Some("steamcommunity.com")) {
        return None;
    }
    Some(format!("steam://openurl/{url}"))
}

fn open_in_steam(link: &str) -> Result<(), Box<dyn std::error::Error>> {
    let target = steam_openurl(link).ok_or("not an http(s) link")?;
    open::that(target)?;
    Ok(())
}

struct Handler {
    text: Signal<String, SyncStorage>,
}

impl ClipboardHandler for Handler {
    fn on_clipboard_change(&mut self) -> CallbackResult {
        // Слушатель сам текст не отдаёт — читаем его здесь, на том же потоке.
        if let Ok(mut clipboard) = Clipboard::new() {
            if let Ok(value) = clipboard.get_text() {
                self.text.set(value);
            }
        }
        CallbackResult::Next
    }

    fn on_clipboard_error(&mut self, error: io::Error) -> CallbackResult {
        eprintln!("{error}");
        CallbackResult::Next
    }
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS } document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        div {
            class: "flex h-dvh flex-col overflow-hidden",
            header {
                class: "shrink-0",
                TopBar {}
            }
            main {
                class: "min-h-0 flex-1 overflow-y-auto",
                Hero {}
            }
        }
    }
}

#[component]
pub fn TopBar() -> Element {
    rsx! {
        if cfg!(target_os = "windows"){
            div { style: "display: flex; height: 36px; background: #202020; color: white; user-select: none;",
                div {
                    style: "flex: 1; display: flex; align-items: center; padding-left: 12px;",
                    onmousedown: move |_| dioxus::desktop::window().drag(),
                    "Steam Workshop Guide"
                }
                button {
                    class: "bg-transparent hover:bg-blue-700",
                    style: "width: 46px; border: 0; color: white;",
                    onclick: move |_| dioxus::desktop::window().set_minimized(true),
                    "—"
                }
                button {
                    class: "bg-transparent hover:bg-red-700",
                    style: "width: 46px; border: 0; color: white;",
                    onclick: move |_| dioxus::desktop::window().close(),
                    "✕"
                }
            }
        }
    }
}

#[component]
pub fn Hero() -> Element {
    let mut text = use_signal_sync(String::new);

    use_hook(move || {
        std::thread::spawn(move || {
            if let Ok(mut clipboard) = Clipboard::new() {
                if let Ok(value) = clipboard.get_text() {
                    text.set(value);
                }
            }
            let mut master = Master::new(Handler { text }).expect("clipboard monitor");
            master.run().expect("clipboard monitor stopped");
        });
    });

    let link = text();
    let steam_url = steam_openurl(&link);

    if steam_url.is_some() {
        dioxus::desktop::window().set_inner_size(dioxus::desktop::LogicalSize::new(500, 335));
        dioxus::desktop::window().set_focus();
    }
    else {
        dioxus::desktop::window().set_inner_size(dioxus::desktop::LogicalSize::new(500, 125));
    }

    rsx! {
        div {
            id: "hero",
            if steam_url.is_some() {
                div {
                    class: "alert",
                    div {
                        class: "bg-red-500 text-white font-bold rounded-t px-4 py-2",
                        "Danger"
                    }
                    div {
                        class: "border border-t-0 border-red-400 rounded-b bg-red-100 px-4 py-3 text-red-700",
                        "Unknown links must be dangerous! You can lose your account if you open unknown links in Steam!"
                    }
                }
                code {
                    style: "display: block; white-space: pre-wrap; word-break: break-word; background-color: #1e1e1e; color: #d4d4d4; padding: 10px; border-radius: 5px;",
                    "{text}"
                }
                button {
                    id: "button",
                    class:"bg-blue-500 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded-full",
                    onclick: move |_| {
                        let link = text.read().clone();
                        if let Err(error) = open_in_steam(&link) {
                            eprintln!("{error}");
                        }
                    },
                    "Open in Steam"
                }
            }
            else {
                div {
                    class: "bg-blue-100 border-t border-b border-blue-500 text-blue-700 px-4 py-3",
                    role: "alert",
                    p {
                        class: "font-bold",
                        "No Steam link in clipboard"
                    }
                    p {
                        class: "text-sm",
                        "Copy a Steam link to your clipboard and it will appear here."
                    }
                }
            }
        }
    }
}
