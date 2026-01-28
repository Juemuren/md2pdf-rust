use super::{markdown_to_html, Backend};
use crate::config::Config;
use anyhow::{Context, Result};
use headless_chrome::{Browser, LaunchOptions, types::PrintToPdfOptions};
use std::fs;
use std::io::Write;
use std::path::Path;
use tempfile::Builder;

pub struct ChromeBackend {
    config: Config,
}

impl ChromeBackend {
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}

const DEFAULT_CSS: &str = r"
body { background: white; margin: 0 auto; padding: 20px; }
pre { background: white; padding: 10px; border-radius: 5px; }
code { background: white; padding: 2px 5px; border-radius: 3px; }
table { border-collapse: collapse; width: 100%; }
th, td { border: 1px solid gray; padding: 8px; }
img { max-width: 100%; }
";

#[async_trait::async_trait]
impl Backend for ChromeBackend {
    async fn convert(&self, input_path: &Path, output_path: &Path) -> Result<()> {
        // 读取 Markdown
        let md_content = fs::read_to_string(input_path)
            .with_context(|| format!("Unable to read file {:?}", input_path))?;
            
        // 读取 CSS 内容
        let css = if let Some(ref css_path) = self.config.css_path {
            match fs::read_to_string(css_path) {
                Ok(content) => content,
                Err(_) => {
                    // 读取失败则回退为内置样式
                    String::from(DEFAULT_CSS)
                }
            }
        } else {
            String::from(DEFAULT_CSS)
        };
        // 转为 HTML
        let html = markdown_to_html(&md_content, &css);

        // 创建临时文件
        let parent_dir = input_path.parent().unwrap_or_else(|| Path::new("."));
        let mut temp_file = Builder::new()
            .prefix("md2pdf_temp_")
            .suffix(".html")
            .tempfile_in(parent_dir)?;
        temp_file.write_all(html.as_bytes())?;
        
        // 获取临时文件的绝对路径
        let temp_path = temp_file.path().canonicalize()?;
        
        // 处理 Windows 和 Unix 路径差异
        let file_url = if cfg!(windows) {
            let path_str = temp_path.to_string_lossy().replace("\\", "/");
            let clean_path = path_str.trim_start_matches("//?/").trim_start_matches("\\\\?\\");
            format!("file:///{}", clean_path)
        } else {
            format!("file://{}", temp_path.to_string_lossy())
        };

        // 启动 Headless Chrome
        let launch_options = LaunchOptions::default_builder()
            .path(Some(std::path::PathBuf::from(&self.config.browser_path)))
            .build()?;
        let browser = Browser::new(launch_options)?;
        let tab = browser.new_tab()?;

        // 导航到临时文件的 URL
        tab.navigate_to(&file_url)?;
        tab.wait_until_navigated()?;

        // 打印 PDF
        let pdf_options = PrintToPdfOptions {
            landscape: Some(self.config.pdf_options.landscape),
            print_background: Some(self.config.pdf_options.print_background),
            margin_top: self.config.pdf_options.margin_top,
            margin_bottom: self.config.pdf_options.margin_bottom,
            margin_left: self.config.pdf_options.margin_left,
            margin_right: self.config.pdf_options.margin_right,
            paper_width: self.config.pdf_options.paper_width,
            paper_height: self.config.pdf_options.paper_height,
            ..Default::default()
        };
        let pdf_data = tab.print_to_pdf(Some(pdf_options))?;
        fs::write(output_path, pdf_data)?;

        Ok(())
    }
}