# md2pdf-rust

一个用 Rust 写的 Markdown 转 PDF 程序。

## 特性

- 可以自定义 CSS 文件
- 可以调用系统自带的 Chrome，无需额外安装 PDF 编译程序

## 使用说明

1. 获取 `md2pdf` 二进制程序
2. 准备一个 **YAML** 配置文件。可以参考 [config.yaml](config.yaml)
3. （可选）准备一个 **CSS** 文件，将相对路径写入配置文件的 `css_path` 字段
4. 运行 `./md2pdf -i input.md -o output.pdf -c config.yaml`

## 原理

1. 解析 Markdown
2. 引用指定的 CSS 文件或者使用程序内置的样式
3. 生成临时的 HTML 文件
4. 使用 Headless Chrome 打印出 PDF

## 技术栈

| 功能                  | 库              |
| :-------------------- | :-------------- |
| 将 Markdown 转为 HTML | pulldown-cmark  |
| 调用 Headless Chrome  | headless_chrome |
| 解析命令行参数        | clap            |
| 解析 YAML 配置文件    | serde_yaml      |
| 创建临时文件          | tempfile        |

## 示例

---

打印 [README.md](README.md) 文件，使用内置样式

完整配置文件

```yaml
browser_path: "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe"
pdf_options:
  landscape: false
  print_background: true
  margin_top: 0.4
  margin_bottom: 0.4
  margin_left: 0.4
  margin_right: 0.4
```

完整命令

```sh
cargo build
./target/debug/md2pdf -i README.md -o README.pdf -c config.yaml
```

![example](images/example-default-1.png)

---

打印 [README.md](README.md) 文件，使用自定义样式 [custom.css](custom.css)

完整配置文件

```yaml
browser_path: "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe"
css_path: "custom.css"
pdf_options:
  landscape: false
  print_background: true
  margin_top: 0
  margin_bottom: 0
  margin_left: 0
  margin_right: 0
```

完整命令

```sh
cargo build
./target/debug/md2pdf -i README.md -o README.pdf -c config.yaml
```

![example](images/example-custom-1.png)
