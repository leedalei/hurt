# Multi-step chained request: press < / > in hurt to inspect each step
GET https://httpbin.org/uuid
Accept: application/json

HTTP 200
[Captures]
trace_id: jsonpath "$.uuid"
[Asserts]
jsonpath "$.uuid" exists

POST https://httpbin.org/anything
Content-Type: application/json
X-Trace-Id: {{trace_id}}
{
  "trace_id": "{{trace_id}}",
  "source": "hurt-chained-demo"
}

HTTP 200
[Asserts]
jsonpath "$.headers.X-Trace-Id" == "{{trace_id}}"
