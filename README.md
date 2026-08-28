# site-analyzer

A command-line tool written in Rust that analyzes a website: HTTP status code,
response headers, page size, timing, and detects the technologies powering it
(web servers, CDNs/hosting, languages, CMS, frameworks, CSS frameworks,
analytics, and more).

![Example output](docs/screenshot.png)

## Features

- Fetches the target URL and reports status code, response time, and page size
- Prints all response headers
- Follows redirects and shows the final resolved URL
- Optionally fetches linked CSS/JS assets to improve detection accuracy
  (e.g. spotting Next.js, React, Bootstrap, jQuery bundles)
- Detects ~35+ technologies across categories:
  - **Web Server**: nginx, Apache, IIS, Caddy, LiteSpeed, Kestrel, Cowboy
  - **CDN/Proxy**: Cloudflare, Fastly, Amazon CloudFront
  - **Hosting**: Vercel, Netlify, GitHub Pages
  - **Language/Runtime**: PHP, ASP.NET, Express (Node.js), Ruby on Rails, Flask, Java
  - **CMS**: WordPress, Drupal, Joomla, Shopify, Magento, Ghost
  - **Framework**: Laravel, Symfony, CodeIgniter, Next.js, Nuxt.js, React, Vue.js, Angular, Svelte, Gatsby
  - **CSS Framework**: Bootstrap, Tailwind CSS, Bulma, Foundation
  - **JS Library**: jQuery
  - **Analytics**: Google Analytics, Google Tag Manager, Facebook Pixel, Hotjar
- Pretty, colored terminal output by default, or `--json` for machine-readable output

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain, edition 2021) and Cargo

## Installation

Clone the repository and build it with Cargo:

```sh
git clone <repo-url> site-analyzer
cd site-analyzer
cargo build --release
```

The compiled binary will be at `target/release/site-analyzer`.

You can also install it directly to your Cargo bin directory:

```sh
cargo install --path .
```

## Usage

```sh
site-analyzer <URL> [OPTIONS]
```

If you run it via `cargo run` during development, prefix arguments with `--`:

```sh
cargo run -- <URL> [OPTIONS]
```

### Arguments

| Argument | Description |
| --- | --- |
| `<URL>` | The URL to analyze (e.g. `example.com` or `https://example.com`). The scheme (`https://`) is added automatically if omitted. |

### Options

| Flag | Default | Description |
| --- | --- | --- |
| `--json` | off | Output results as JSON instead of pretty-printed text |
| `--timeout <SECONDS>` | `10` | Request timeout in seconds |
| `--no-assets` | off | Skip fetching linked CSS/JS assets (faster, but less accurate detection) |
| `--max-assets <N>` | `6` | Maximum number of linked assets to fetch for deeper technology detection |
| `-h`, `--help` | | Print help |
| `-V`, `--version` | | Print version |

### Examples

Analyze a site with default pretty output:

```sh
site-analyzer example.com
```

Get machine-readable JSON output (useful for piping into `jq` or scripts):

```sh
site-analyzer --json example.com | jq '.technologies'
```

Skip fetching CSS/JS assets for a faster, headers/HTML-only scan:

```sh
site-analyzer --no-assets example.com
```

Increase the timeout for slow sites and fetch more assets for deeper detection:

```sh
site-analyzer --timeout 20 --max-assets 15 example.com
```

## Example output

```
Site Analyzer

URL:         https://wordpress.com
Final URL:   https://wordpress.com/
Status:      200 OK
Time:        521 ms
Size:        359.66 KB
Type:        text/html; charset=utf-8

Headers:
  server: nginx
  ...

Technologies detected:
  Analytics        Google Analytics
  CMS              WordPress
  JS Library       jQuery
  Web Server       nginx
```

See [`docs/screenshot.png`](docs/screenshot.png) for a full terminal screenshot.

## Project structure

```
src/
  main.rs        CLI entry point, orchestrates fetch -> detect -> output
  fetcher.rs      HTTP fetching (page + linked assets) via reqwest
  detectors.rs    Technology detection rules engine
  output.rs       Pretty (colored) and JSON output rendering
  models.rs       Shared data structures (PageContext, AnalysisResult, Detection)
```

## How detection works

The tool builds a `PageContext` from the response headers, cookies, HTML body,
and (optionally) the content of linked CSS/JS assets. A set of built-in
detector rules then check this context for specific signatures — response
header values, cookie names, HTML markers, or asset URL/content patterns — to
identify the technologies in use.

## License

No license specified.
