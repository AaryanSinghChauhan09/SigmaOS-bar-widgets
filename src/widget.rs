//! Bar widget catalog — built-in widget specs plus a user widget
//! registry persisted as JSON.
//!
//! Each widget spec declares its category, config keys it understands,
//! default refresh interval, and whether it needs a command backend.
//! User-defined widgets (`custom/*`) are stored in the registry file.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Errors for widget registry operations.
#[derive(Debug)]
pub enum WidgetError {
    Io(std::io::Error),
    Json(serde_json::Error),
    /// Widget name already registered
    Duplicate(String),
    /// Widget name not found
    NotFound(String),
    /// Bad widget name (empty or contains '/'; custom widgets use
    /// `custom/` prefix for namespacing)
    BadName(String),
}

impl std::fmt::Display for WidgetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "i/o: {e}"),
            Self::Json(e) => write!(f, "json: {e}"),
            Self::Duplicate(n) => write!(f, "widget '{n}' already registered"),
            Self::NotFound(n) => write!(f, "no widget '{n}'"),
            Self::BadName(n) => write!(f, "bad widget name '{n}'"),
        }
    }
}

impl std::error::Error for WidgetError {}

impl From<std::io::Error> for WidgetError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<serde_json::Error> for WidgetError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

/// Widget category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    /// System metrics: cpu, memory, disk, net, battery
    System,
    /// Time: clock, calendar, uptime
    Time,
    /// Audio: volume, microphone
    Audio,
    /// Desktop state: workspaces, window, tray, launcher
    Desktop,
    /// Hardware/media: media, brightness, temperature
    Hardware,
    /// User-defined
    Custom,
    /// Power/session: idle, lock, suspend
    Session,
    /// Network: network, vpn, bluetooth
    Network,
}

impl Category {
    /// All categories.
    pub const ALL: [Category; 8] = [
        Self::System,
        Self::Time,
        Self::Audio,
        Self::Desktop,
        Self::Hardware,
        Self::Custom,
        Self::Session,
        Self::Network,
    ];
}

impl std::fmt::Display for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::System => "system",
            Self::Time => "time",
            Self::Audio => "audio",
            Self::Desktop => "desktop",
            Self::Hardware => "hardware",
            Self::Custom => "custom",
            Self::Session => "session",
            Self::Network => "network",
        })
    }
}

/// A widget specification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetSpec {
    /// Widget name (e.g. "clock", "cpu", "custom/foo").
    pub name: String,
    /// Human description.
    #[serde(default)]
    pub description: String,
    /// Category.
    #[serde(default = "default_category")]
    pub category: Category,
    /// Default refresh interval in seconds (0 = event-driven).
    #[serde(default)]
    pub interval: u64,
    /// Config keys this widget accepts (for validation/docs).
    #[serde(default)]
    pub config_keys: Vec<String>,
    /// Whether the widget is built-in (vs user-registered).
    #[serde(default = "default_true", skip_serializing)]
    pub builtin: bool,
}

fn default_category() -> Category {
    Category::System
}
fn default_true() -> bool {
    true
}

/// Built-in widget catalog.
pub fn builtin_widgets() -> Vec<WidgetSpec> {
    let w = |name: &str, desc: &str, cat: Category, interval: u64, keys: &[&str]| WidgetSpec {
        name: name.into(),
        description: desc.into(),
        category: cat,
        interval,
        config_keys: keys.iter().map(|s| s.to_string()).collect(),
        builtin: true,
    };
    vec![
        w(
            "clock",
            "Current time",
            Category::Time,
            1,
            &["format", "timezone", "tooltip"],
        ),
        w(
            "calendar",
            "Date",
            Category::Time,
            60,
            &["format", "tooltip"],
        ),
        w("uptime", "System uptime", Category::Time, 60, &["tooltip"]),
        w(
            "cpu",
            "CPU usage %",
            Category::System,
            2,
            &["format", "interval", "tooltip"],
        ),
        w(
            "memory",
            "RAM usage",
            Category::System,
            5,
            &["format", "interval", "tooltip"],
        ),
        w(
            "disk",
            "Disk usage",
            Category::System,
            30,
            &["path", "format", "interval", "tooltip"],
        ),
        w(
            "net",
            "Network throughput",
            Category::Network,
            2,
            &["interface", "format", "tooltip"],
        ),
        w(
            "network",
            "Network status",
            Category::Network,
            5,
            &["format", "tooltip", "format-disconnected"],
        ),
        w(
            "vpn",
            "VPN status",
            Category::Network,
            10,
            &["format", "tooltip"],
        ),
        w(
            "bluetooth",
            "Bluetooth state",
            Category::Network,
            10,
            &["format", "tooltip"],
        ),
        w(
            "volume",
            "Audio output volume",
            Category::Audio,
            0,
            &[
                "format",
                "tooltip",
                "on-click",
                "on-scroll-up",
                "on-scroll-down",
            ],
        ),
        w(
            "microphone",
            "Mic mute state",
            Category::Audio,
            0,
            &["format", "tooltip"],
        ),
        w(
            "media",
            "Media player controls",
            Category::Desktop,
            1,
            &[
                "format",
                "format-paused",
                "on-click",
                "on-scroll-up",
                "on-scroll-down",
                "icons",
            ],
        ),
        w(
            "workspaces",
            "Workspace indicators",
            Category::Desktop,
            0,
            &[
                "format",
                "on-click",
                "all-monitors",
                "icons",
                "persistent-workspaces",
            ],
        ),
        w(
            "window",
            "Active window title",
            Category::Desktop,
            0,
            &["format", "max-length", "separators", "tooltip"],
        ),
        w(
            "tray",
            "System tray icons",
            Category::Desktop,
            0,
            &["icon-size", "spacing", "tooltip"],
        ),
        w(
            "launcher",
            "Application launcher button",
            Category::Desktop,
            0,
            &["icon", "on-click", "tooltip"],
        ),
        w(
            "battery",
            "Battery level",
            Category::Hardware,
            30,
            &["format", "format-charging", "tooltip", "states"],
        ),
        w(
            "brightness",
            "Display brightness",
            Category::Hardware,
            2,
            &["format", "on-scroll-up", "on-scroll-down", "device"],
        ),
        w(
            "temperature",
            "CPU/GPU temperature",
            Category::Hardware,
            5,
            &["format", "hwmon", "tooltip", "critical"],
        ),
        w(
            "idle",
            "Idle inhibitor status",
            Category::Session,
            5,
            &["format", "tooltip", "inhibitors"],
        ),
        w(
            "lock",
            "Screen lock button",
            Category::Session,
            0,
            &["icon", "on-click", "tooltip"],
        ),
        w(
            "suspend",
            "Suspend button",
            Category::Session,
            0,
            &["icon", "on-click", "tooltip"],
        ),
        w(
            "custom/script",
            "Custom script output",
            Category::Custom,
            5,
            &["exec", "interval", "return-type", "tooltip"],
        ),
        w(
            "custom/poll",
            "Polled command output",
            Category::Custom,
            5,
            &["exec", "interval", "return-type", "tooltip", "regex"],
        ),
    ]
}

/// User widget registry — custom widgets persisted as JSON.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WidgetRegistry {
    /// name -> spec for user-registered widgets.
    #[serde(default)]
    pub widgets: BTreeMap<String, WidgetSpec>,
}

impl WidgetRegistry {
    /// Empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Load registry from JSON file.
    pub fn load(path: &Path) -> Result<Self, WidgetError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::new()),
            Err(e) => Err(e.into()),
        }
    }

    /// Save registry to JSON file.
    pub fn save(&self, path: &Path) -> Result<(), WidgetError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    /// Register a custom widget.
    pub fn register(&mut self, spec: WidgetSpec) -> Result<(), WidgetError> {
        if spec.name.trim().is_empty()
            || spec.name.contains('/') && !spec.name.starts_with("custom/")
        {
            return Err(WidgetError::BadName(spec.name.clone()));
        }
        if builtin_widgets().iter().any(|b| b.name == spec.name)
            || self.widgets.contains_key(&spec.name)
        {
            return Err(WidgetError::Duplicate(spec.name));
        }
        let mut spec = spec;
        spec.builtin = false;
        self.widgets.insert(spec.name.clone(), spec);
        Ok(())
    }

    /// Remove a user widget.
    pub fn remove(&mut self, name: &str) -> bool {
        self.widgets.remove(name).is_some()
    }

    /// Look up a widget by name: builtins first, then user registry.
    pub fn get(&self, name: &str) -> Option<WidgetSpec> {
        builtin_widgets()
            .into_iter()
            .find(|w| w.name == name)
            .or_else(|| self.widgets.get(name).cloned())
    }

    /// All known widgets: builtins + user, sorted by name.
    pub fn all(&self) -> Vec<WidgetSpec> {
        let mut all = builtin_widgets();
        all.extend(self.widgets.values().cloned());
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }

    /// Widgets in a category.
    pub fn in_category(&self, cat: Category) -> Vec<WidgetSpec> {
        self.all()
            .into_iter()
            .filter(|w| w.category == cat)
            .collect()
    }

    /// Validate a config object against a widget's known config_keys.
    /// Returns unknown keys (warning list, not error — widgets may gain
    /// keys over versions).
    pub fn unknown_config_keys(
        &self,
        name: &str,
        config: &serde_json::Map<String, Value>,
    ) -> Vec<String> {
        match self.get(name) {
            Some(spec) if !spec.config_keys.is_empty() => config
                .keys()
                .filter(|k| !spec.config_keys.contains(k))
                .cloned()
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Default registry path candidates.
    pub fn default_paths() -> Vec<PathBuf> {
        let mut v = Vec::new();
        if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
            v.push(PathBuf::from(x).join("bar-widgets/widgets.json"));
        }
        if let Ok(h) = std::env::var("HOME") {
            v.push(PathBuf::from(h).join(".config/bar-widgets/widgets.json"));
        }
        v.push(PathBuf::from("/etc/xdg/bar-widgets/widgets.json"));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_catalog_present() {
        let reg = WidgetRegistry::new();
        let all = reg.all();
        assert!(all.len() >= 20);
        assert!(reg.get("clock").is_some());
        assert!(reg.get("cpu").is_some());
        assert!(reg.get("nonexistent").is_none());
    }

    #[test]
    fn register_custom_widget() {
        let mut reg = WidgetRegistry::new();
        reg.register(WidgetSpec {
            name: "custom/my-widget".into(),
            description: "test".into(),
            category: Category::Custom,
            interval: 10,
            config_keys: vec!["exec".into()],
            builtin: true, // will be forced false
        })
        .unwrap();
        let w = reg.get("custom/my-widget").unwrap();
        assert!(!w.builtin);
        assert!(reg
            .register(WidgetSpec {
                name: "custom/my-widget".into(),
                description: String::new(),
                category: Category::Custom,
                interval: 0,
                config_keys: vec![],
                builtin: false,
            })
            .is_err()); // duplicate
        assert!(reg
            .register(WidgetSpec {
                name: "clock".into(), // builtin name
                description: String::new(),
                category: Category::Custom,
                interval: 0,
                config_keys: vec![],
                builtin: false,
            })
            .is_err());
    }

    #[test]
    fn registry_persistence() {
        let dir = std::env::temp_dir().join(format!("bw-test-{}", std::process::id()));
        let path = dir.join("widgets.json");
        let mut reg = WidgetRegistry::new();
        reg.register(WidgetSpec {
            name: "custom/persisted".into(),
            description: "d".into(),
            category: Category::Custom,
            interval: 5,
            config_keys: vec![],
            builtin: false,
        })
        .unwrap();
        reg.save(&path).unwrap();
        let reg2 = WidgetRegistry::load(&path).unwrap();
        assert!(reg2.get("custom/persisted").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_keys_detection() {
        let reg = WidgetRegistry::new();
        let mut cfg = serde_json::Map::new();
        cfg.insert("format".into(), Value::String("%H".into()));
        cfg.insert("bogus".into(), Value::Null);
        let unknown = reg.unknown_config_keys("clock", &cfg);
        assert_eq!(unknown, vec!["bogus"]);
    }
}
