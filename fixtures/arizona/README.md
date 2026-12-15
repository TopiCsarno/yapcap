# Arizona gateway research fixtures

Captured: 2026-10-25. All requests were read-only and unauthenticated. No model inference calls were made.

- `models_missing_key_401.json`: exact JSON body from `GET https://ai-assistant.responsibleai.arizona.edu/v1/models` without an Authorization header. HTTP status `401`; content type `application/json`.
- `unauthenticated_routes.json`: normalized observations of unauthenticated route behavior. This is research metadata, not a gateway response schema or a parser fixture. Login query parameters and opaque state values were omitted.

No authenticated usage success or failure response has been captured. Do not treat the route observations or the user's dashboard screenshot as evidence of an API-key-accessible usage endpoint.

See [gateway contract research](../../docs/arizona-gateway-contract.md) for sources, documented error categories, remaining questions, and provisional scope.
