# Prefetch for Rust

Read websites as Markdown, retrieve company profiles, search the web, and run crawls with the [Prefetch API](https://docs.prefetch.io).

## Get started

Requires Rust stable and Cargo. From this repository's root, run

```sh
cargo build
```

In your app, run `cargo add --path /absolute/path/to/prefetch-rust`, `cargo add serde_json` and `cargo add tokio --features macros,rt-multi-thread`. Set `PREFETCH_API_KEY` to a [dashboard key](https://prefetch.io/dashboard) in your server environment.

```rust
use prefetch_sdk::Client;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), prefetch_sdk::Error> {
    let client = Client::from_env()?;
    let page = client.scrape(json!({
        "url": "https://example.org", "formats": ["markdown", "links"]
    })).await?;
    println!("{}", page["data"]["markdown"]["content"]);
    Ok(())
}
```

## Start a crawl and check its progress

Use this snippet with the client above inside the main function. Submission returns a job ID. A single status call may still report `pending` or `running`. Check again later and page through results with `skip` and `limit`.

```rust
let job = client.crawl(json!({"url":"https://example.org", "limit":5})).await?;
let id = job["data"]["id"].as_str().expect("crawl ID");
let status = client.crawl_status(id, json!({"skip":0, "limit":5})).await?;
println!("{}", status["data"]["status"]);
```

## Requests and errors

Supply path arguments first, followed by a `serde_json::Value` object for operations with options. Use `json!({})` for empty query options. `Client::with_options(key, base_url, timeout)` accepts a `Duration`. Match `Error::Api { status, body, .. }` for API failures and `Error::Transport` for HTTP client failures.

The client keeps the full JSON response, including `data` and `meta` when present. The default timeout is 120 seconds. Requests are never automatically retried. Check `error_code`, `retryable`, and `retryAfterSeconds` before retrying. Repeating a submission can create a second job.

## Methods

Use the [API documentation](https://docs.prefetch.io) for available fields and credit costs. Batch operations accept `scrape`, `brand`, `company`, `enrich`, `classify`, `styleguide`, or `screenshot` as the endpoint. Availability of browser sessions and specialized scrapers depends on the server deployment.

| Method | HTTP request |
| --- | --- |
| `open_browser` | `POST /browser` |
| `list_browsers` | `GET /browser` |
| `get_browser` | `GET /browser/{id}` |
| `close_browser` | `DELETE /browser/{id}` |
| `browser_actions` | `POST /browser/{id}/actions` |
| `brand` | `GET /brand` |
| `enrich` | `GET /enrich` |
| `classify` | `GET /classify` |
| `company` | `GET /company` |
| `screenshot` | `GET /screenshot` |
| `styleguide` | `GET /styleguide` |
| `resolve` | `GET /resolve` |
| `transaction` | `POST /transaction` |
| `scrape` | `POST /scrape` |
| `google_search` | `POST /scrape/google/search` |
| `amazon_search` | `POST /scrape/amazon/search` |
| `amazon_product` | `POST /scrape/amazon/product` |
| `map` | `GET /map` |
| `search` | `POST /search` |
| `answers` | `POST /answers` |
| `crawl` | `POST /crawl` |
| `crawl_status` | `GET /crawl/{id}` |
| `cancel_crawl` | `DELETE /crawl/{id}` |
| `crawl_errors` | `GET /crawl/{id}/errors` |
| `batch` | `POST /batch/{endpoint}` |
| `batch_status` | `GET /batch/{endpoint}/{id}` |
| `cancel_batch` | `DELETE /batch/{endpoint}/{id}` |
| `batch_errors` | `GET /batch/{endpoint}/{id}/errors` |
| `create_monitor` | `POST /monitor` |
| `list_monitors` | `GET /monitor` |
| `preview_monitor` | `POST /monitor/preview` |
| `get_monitor` | `GET /monitor/{id}` |
| `update_monitor` | `PATCH /monitor/{id}` |
| `delete_monitor` | `DELETE /monitor/{id}` |
| `run_monitor` | `POST /monitor/{id}/run` |
| `monitor_checks` | `GET /monitor/{id}/checks` |
| `monitor_check` | `GET /monitor/{id}/checks/{checkId}` |
| `logo_token` | `GET /logo/token` |
| `rotate_logo_token` | `POST /logo/token/rotate` |

## Tests

Run `cargo test`. Tests use a local HTTP server and a dummy key.

## License

[MIT](LICENSE)
