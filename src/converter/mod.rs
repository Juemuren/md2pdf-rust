pub mod chrome;

use anyhow::Result;
use std::path::Path;

// 定义转换后端接口
#[async_trait::async_trait]
pub trait Backend {
    async fn convert(&self, input_path: &Path, output_path: &Path) -> Result<()>;
}

// Markdown 转 HTML 辅助函数
pub fn markdown_to_html(md: &str) -> String {
    use pulldown_cmark::{html, Options, Parser};
    
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_TASKLISTS);
    
    let parser = Parser::new_ext(md, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    
    // 包装一下 HTML 和 CSS
    format!(
        r#"
<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<style>
    body {{ font-family: sans-serif; line-height: 1.6; max-width: 800px; margin: 0 auto; padding: 20px; }}
    pre {{ background: #f4f4f4; padding: 10px; border-radius: 5px; }}
    code {{ background: #f4f4f4; padding: 2px 5px; border-radius: 3px; }}
    table {{ border-collapse: collapse; width: 100%; }}
    th, td {{ border: 1px solid #ddd; padding: 8px; }}
    th {{ background-color: #f2f2f2; }}
    img {{ max-width: 100%; }}
</style>
</head>
<body>
{}
</body>
</html>
        "#,
        html_output
    )
}