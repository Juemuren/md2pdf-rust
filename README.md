# md2pdf-rust

一个用 Rust 写的 Markdown 转 PDF 程序。

## 技术栈 & 原理

1. 使用 pulldown-cmark 库将 Markdown 转为 HTML
2. 使用 Headless Chrome 将 HTML 打印为 PDF