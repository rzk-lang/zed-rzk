; Follow Zed's language extension guide for fenced code and inline Markdown.
; Each fence has its own syntax tree. The server sees the complete document.
(fenced_code_block
  (info_string (language) @injection.language)
  (code_fence_content) @injection.content)

([(inline) (pipe_table_cell)] @injection.content
  (#set! injection.language "markdown-inline"))

((minus_metadata) @injection.content
  (#set! injection.language "yaml"))

((html_block) @injection.content
  (#set! injection.language "html"))
