use pulldown_cmark::{html, Options, Parser};

const HTML_TEMPLATE_START: &str = r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<style>
body {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.6;
  color: #24292e;
  max-width: 900px;
  margin: 0 auto;
  padding: 32px;
}
h1, h2, h3, h4, h5, h6 {
  margin-top: 24px;
  margin-bottom: 16px;
  font-weight: 600;
  line-height: 1.25;
}
h1 { font-size: 2em; border-bottom: 1px solid #eaecef; padding-bottom: .3em; }
h2 { font-size: 1.5em; border-bottom: 1px solid #eaecef; padding-bottom: .3em; }
h3 { font-size: 1.25em; }
p { margin-top: 0; margin-bottom: 16px; }
a { color: #0366d6; text-decoration: none; }
a:hover { text-decoration: underline; }
code {
  background: #f6f8fa;
  padding: 0.2em 0.4em;
  border-radius: 3px;
  font-size: 85%;
  font-family: "SFMono-Regular", Consolas, "Liberation Mono", Menlo, monospace;
}
pre {
  background: #f6f8fa;
  padding: 16px;
  border-radius: 6px;
  overflow-x: auto;
  line-height: 1.45;
}
pre code {
  background: transparent;
  padding: 0;
  font-size: 85%;
}
blockquote {
  margin: 0;
  padding: 0 16px;
  color: #6a737d;
  border-left: 4px solid #dfe2e5;
}
table {
  border-collapse: collapse;
  border-spacing: 0;
  width: 100%;
  margin-bottom: 16px;
}
table th, table td {
  padding: 6px 13px;
  border: 1px solid #dfe2e5;
}
table th {
  font-weight: 600;
  background: #f6f8fa;
}
table tr:nth-child(2n) {
  background: #f6f8fa;
}
img {
  max-width: 100%;
  height: auto;
}
hr {
  height: 0.25em;
  padding: 0;
  margin: 24px 0;
  background-color: #e1e4e8;
  border: 0;
}
ul, ol {
  padding-left: 2em;
  margin-bottom: 16px;
}
li + li {
  margin-top: 0.25em;
}
.task-list-item {
  list-style-type: none;
  margin-left: -1.5em;
}
.task-list-item input {
  margin-right: 0.5em;
}
del {
  color: #6a737d;
}
</style>
</head>
<body>
"#;

const HTML_TEMPLATE_END: &str = r#"
</body>
</html>"#;

pub fn md_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let parser = Parser::new_ext(markdown, options);

    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    format!("{}{}{}", HTML_TEMPLATE_START, html_output, HTML_TEMPLATE_END)
}
