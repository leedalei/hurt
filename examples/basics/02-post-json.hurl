# POST JSON payload with custom headers and assertions
POST https://httpbin.org/post
Content-Type: application/json
X-Client: hurt-tui
{
  "project": "hurt",
  "language": "Rust",
  "open_source": true,
  "features": ["TUI", "Hurl", "Themes", "i18n"]
}

HTTP 200
[Asserts]
jsonpath "$.json.project" == "hurt"
jsonpath "$.json.features" count == 4
