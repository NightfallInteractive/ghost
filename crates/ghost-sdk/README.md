# Ghost SDK

The SDK provides an optional HTTP client for hosted status and capability discovery. It is a standalone workspace member. An application opts in by depending on `ghost-sdk` and invoking the client from its own async runtime.

```rust
use ghost_sdk::{Error, hosted::{HostedClient, Response, Capabilities}};

async fn discover() -> Result<Response<Capabilities>, Error> {
    let client = HostedClient::official()?;
    client.status().await?;
    client.capabilities().await
}
```

Use `HostedClient::new("https://provider.example")` for a compatible service or `HostedClient::new("http://127.0.0.1:8787")` for local development. The official default is `https://api.getghost.org`. The client supports API version 1, keeps capability names open for compatible additions, and returns typed errors for HTTP failures, unsupported versions, timeouts, and invalid responses. Requests have a two-second connection timeout and a five-second total timeout. Client construction is local. Apps can keep local operations available when hosted discovery fails.
