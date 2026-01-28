pub mod chrome;

use anyhow::Result;
use std::path::Path;

// 定义转换后端接口
#[async_trait::async_trait]
pub trait Backend {
    async fn convert(&self, input_path: &Path, output_path: &Path) -> Result<()>;
}

// Markdown 转 HTML 辅助函数
pub fn markdown_to_html(md: &str, css: &str) -> String {
    use pulldown_cmark::{html, Options, Parser};

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(md, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    // 包装 HTML 和 CSS
    format!(
        r#"
<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<style>
{}
</style>
</head>
<body>
{}
</body>
</html>
        "#,
        css,
        html_output
    )
}