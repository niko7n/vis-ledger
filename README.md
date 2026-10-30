# vis-ledger

Personal finance visualisation with automatic transaction categorization and tagging. This app runs fully on your own hardware and
other devices on the same network (e.g. an iPhone) can use it as an installable PWA over local HTTPS (and the correct firewall rules).

This App is in early active development.


## Requirements

- Ports **80** and **443** free on the host
- mDNS on the host so other devices can resolve `<hostname>.local`
  (Linux: `avahi-daemon`, preinstalled on Ubuntu/Pop!_OS; macOS/Windows: built in)


## Install

1. **Configure**
   ```sh
   cp .env.example .env
   hostname          # e.g. "my-pc" -> set VL_HOSTNAME=my-pc.local in .env
   ```

2. **Build and start**
   ```sh
   docker compose up -d --build
   ```
   The first build compiles the Rust backend and can takes several minutes.

3. **Download the LLM** (only when using the bundled Ollama container)
   ```sh
   docker compose exec ollama ollama pull qwen3.5:2b
   ```

4. **Trust the local certificate** on every device that uses the app (see below), then open
   `https://<VL_HOSTNAME>`, also on the PC itself. Plain `http://localhost` will not work, because
   the app only accepts requests from the configured origin.

### Using an Ollama installed on the host

1. Remove `COMPOSE_PROFILES=ollama` from `.env`.
2. Set `VL_OLLAMA_URL=http://host.docker.internal:11434`.
3. Make Ollama listen beyond localhost: `OLLAMA_HOST=0.0.0.0` (on systemd:
   `sudo systemctl edit ollama` → `[Service]` `Environment="OLLAMA_HOST=0.0.0.0"`).
4. `ollama pull qwen3.5:2b`, then `docker compose up -d`.
    ```sh
    docker compose exec ollama ollama pull qwen3.5:2b
   ```

### Trusting the local certificate

Caddy creates its own certificate authority (CA) on first start and keeps it in `./caddy/data`.
Every device must trust this CA once. If you delete `./caddy`, a new CA is created and you
must repeat this.

**iPhone / iPad**
1. In Safari open `http://<VL_HOSTNAME>/root.crt` and allow the profile download.
2. Settings → General → VPN & Device Management → install the "Caddy Local Authority" profile.
3. Settings → General → About → Certificate Trust Settings → enable full trust for it.
4. Open `https://<VL_HOSTNAME>` in Safari → Share → **Add to Home Screen**.

**Android**: download the same URL, then Settings → Security → Encryption & credentials →
Install a certificate → CA certificate.

**Linux PC (Chrome/Chromium)**

```sh
docker compose cp reverse-proxy:/data/caddy/pki/authorities/local/root.crt ./caddy-root.crt
certutil -d sql:$HOME/.pki/nssdb -A -t "C,," -n "Caddy Local CA" -i caddy-root.crt   # from libnss3-tools
```

**Firefox**: Settings → Privacy & Security → Certificates → View Certificates → Authorities → Import.


## Update

```sh
git pull
docker compose up -d --build
```


## Data
For now, the uploaded transaction data is stored **unencrypted** in the `./data` folder.

| Folder       | Content                                  |
|--------------|------------------------------------------|
| `./data`     | Your databases (SQLite + LanceDB)        |
| `./hf-cache` | Embedding model, re-downloadable         |
| `./ollama`   | LLM models, re-downloadable              |
| `./caddy`    | Local CA and certificates                |

Back up `./data` while the stack is stopped (`docker compose stop backend`).
