# Latency and compression

Measured on 2026-12-04 from a machine that reaches Railway's Paris edge (`cdg1`), 3 runs per path.

| Path | Before | After |
|---|---|---|
| `/futur/2030`, `/musee`, `/futur/bilan` | ~270 ms | **~110 ms** |
| `/api/futur` (JSON) | 7,577 B, ~260 ms | **2,923 B** (Brotli), ~110 ms |
| `/passe` (animated) | 3.27 s | **1.61 s** |
| `/` (animated) | 1.65 s | 1.51 s |
| `/voyage` (animation) | 3.0 s | 2.85 s |

## Where the time went

| Phase | Before | Notes |
|---|---|---|
| DNS + TCP + TLS | ~80 ms | Ends at Railway's nearest edge (Paris), already fast |
| Edge → server → first byte | ~180 ms | The server ran in `us-west2`: every request crossed the Atlantic |
| Server work | < 1 ms | Rendering a screen is microseconds |
| Animation | 1.4–3 s | Delays added on purpose between lines |

## Decisions

**Region: `europe-west4` (Amsterdam).** The jury is in France. Railway has no Paris region; Amsterdam is the closest. Set with `railway scale --service mnemosyne eu-west=1 sfo=0`. The `/data` volume (votes) moved with the service. This alone took the first byte from ~270 ms to ~110 ms. What is left is mostly the TCP + TLS handshake with the edge.

**Animation budget: 1.5 s per page** (`texte_anime` in `src/pages.rs`). Each line waits at most 40 ms, and the whole page at most 1.5 s, so long pages like `/passe` scroll faster. `/voyage` keeps its own 3 s cap: it is the dedicated animation command. The first line is always sent immediately.

**Compression: Brotli level 5, gzip as fallback** (`CompressionLayer` in `src/lib.rs`), picked per request from `Accept-Encoding`. On a tie, Brotli wins.

**The terminal film is not served by our server.** `/film.mp4` (2.4 MB, 63 s, H.264 960×540) answers with a 307 to Cloudflare R2, next to the photos. R2 serves byte ranges, so mpv starts playing at once, and Railway only sends the redirect.

Benchmark (Rust `brotli` and `flate2`, the encoders tower-http uses), on our JSON and on a 132 KB minified JS bundle:

| | JSON 7.5 KB | JS 132 KB | Time on the bundle |
|---|---|---|---|
| Brotli 4 (tower-http default) | 3,096 B | 43,519 B | 2.1 ms |
| **Brotli 5 (chosen)** | **2,923 B** | **41,037 B** | **3.5 ms** |
| Brotli 6 | 2,921 B | 40,717 B | 4.2 ms |
| Brotli 9 | 2,919 B | 40,293 B | 15.3 ms |
| gzip 6 | 2,951 B | 42,977 B | 3.5 ms |

- Brotli 5 beats gzip on both payloads at gzip's speed. The default Brotli 4 loses to gzip, and levels above 5 cost 2–4× the CPU for about 1%.
- zstd is left out: it adds a C library to the build and wins nothing at these sizes.
- **curl screens (`text/plain`) are never compressed by the server.** curl only asks with `--compressed`, and the jury's command does not use it. A compressor would also hold back the animated lines and send them in a burst.
- Railway's edge itself gzips (or zstd-compresses) the fixed-size text pages when a client asks. It leaves the streamed pages alone, so the animation still works with `curl --compressed`.

## Not done, on purpose

- **Edge caching (Railway CDN):** every page shows live vote counts, so it must not be cached. Pages send `Cache-Control: no-store`.
- **Long cache for the web app's files:** worth adding once the team's build is known. With hashed file names (`/assets/index-3f2a.js`), they can be cached for a year with `Cache-Control: immutable`.

## Deploy notes

- Railway injects `PORT=8080`, which overrides the Dockerfile's `PORT=3000`, so the public domain targets port 8080.
- Send `X-Railway-Debug: 1` to see which region answered (`x-railway-upstream-zone`) and which edge (`x-railway-edge`).

## Measuring again

```sh
U=https://mnemosyne-production-bb9beee5.up.railway.app
for p in / /passe /futur/2030 /musee /api/futur; do
  curl -s -o /dev/null -w "$p  ttfb=%{time_starttransfer}  total=%{time_total}  %{size_download} B\n" "$U$p"
done
```

On Windows Git Bash, run `export MSYS_NO_PATHCONV=1` first and use `-o NUL`. Otherwise Git Bash rewrites `/passe` into a Windows path, and `curl.exe` cannot write to `/dev/null`.
