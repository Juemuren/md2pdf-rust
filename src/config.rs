use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    pub browser_path: String,
    pub pdf_options: PdfConfig,
    pub css_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PdfConfig {
    pub landscape: bool,
    pub print_background: bool,
    pub margin_top: Option<f64>,
    pub margin_bottom: Option<f64>,
    pub margin_left: Option<f64>,
    pub margin_right: Option<f64>,
    pub paper_width: Option<f64>,
    pub paper_height: Option<f64>,
}

impl Default for Config {
    fn default() -> Self {
        // 根据操作系统设置默认路径
        let default_path = if cfg!(target_os = "windows") {
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
        } else {
            "/usr/bin/google-chrome"
        };

        Config {
            browser_path: default_path.to_string(),
            pdf_options: PdfConfig {
                landscape: false,
                print_background: true,
                margin_top: Some(0.4),
                margin_bottom: Some(0.4),
                margin_left: Some(0.4),
                margin_right: Some(0.4),
                paper_width: None,
                paper_height: None,
            },
            css_path: None,
        }
    }
}

pub fn load_config(path: Option<PathBuf>) -> anyhow::Result<Config> {
    if let Some(p) = path {
        if p.exists() {
            let content = std::fs::read_to_string(p)?;
            let config: Config = serde_yaml::from_str(&content)?;
            return Ok(config);
        }
    }
    // 如果没有配置文件，返回默认配置
    Ok(Config::default())
}