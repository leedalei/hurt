# Basic GET request with query params, captures and assertions
GET https://httpbin.org/get?tool=hurt&fast=true
User-Agent: hurt-tui/0.1
Accept: application/json

HTTP 200
[Captures]
origin_ip: jsonpath "$.origin"
[Asserts]
header "Content-Type" contains "application/json"
jsonpath "$.args.tool" == "hurt"
