# Detectors Catalog (Generated from `leaklens_core::rules_extra::RULE_CATALOG`)

Total rules: **42** (36 credential/provider + 6 opt-in PII pack, OFF by default).

| Rule ID | Provider | Severity | Primary Signal | PII Pack | Why Flagged | Safe Example |
|---|---|---|---|---|---|---|
| `aws.access_key_id` | AWS | `High` | `pattern` | default | Matches AKIA/ASIA 20-char access key prefix | `AKIA<16 uppercase alnum>` |
| `aws.secret_access_key` | AWS | `Critical` | `context` | default | Assigned 40-char secret next to AWS secret key name | `aws_secret_access_key=<40 base64>` |
| `gcp.api_key` | Google Cloud | `High` | `pattern` | default | Matches AIza 39-char API key format | `AIza<35 alnum/_->` |
| `gcp.service_account_json` | GCP / Firebase | `Critical` | `structure` | default | Contains service_account private_key_id JSON structure | `"type":"service_account"` |
| `azure.storage_conn_str` | Azure | `Critical` | `structure` | default | Contains AccountKey= connection string field | `AccountKey=<base64>` |
| `azure.sas_token` | Azure | `High` | `structure` | default | URL query includes sig= and sv= SAS parameters | `?sv=2022-11-02&sig=<b64>` |
| `github.classic_token` | GitHub | `High` | `validator` | default | Matches ghp_/gho_/ghu_/ghs_/ghr_ token format | `ghp_<36 alnum>` |
| `github.fine_grained_pat` | GitHub | `High` | `pattern` | default | Matches github_pat_ prefix and body length | `github_pat_<82 alnum>` |
| `gitlab.pat` | GitLab | `High` | `pattern` | default | Matches glpat- personal access token prefix | `glpat-<20 alnum>` |
| `npm.token` | npm | `High` | `pattern` | default | Matches npm_ granular/classic token prefix | `npm_<36 alnum>` |
| `pypi.token` | PyPI | `High` | `pattern` | default | Matches pypi- API token prefix | `pypi-<base64url>` |
| `stripe.secret_key` | Stripe | `Critical` | `pattern` | default | Matches sk_live_ or rk_live_ secret key prefix | `sk_live_<24+ alnum>` |
| `stripe.webhook_secret` | Stripe | `High` | `pattern` | default | Matches whsec_ signing secret prefix | `whsec_<32+ alnum>` |
| `slack.token` | Slack | `High` | `pattern` | default | Matches xox* token prefix and structure | `xox[baprs]-<segments>` |
| `slack.webhook` | Slack | `Medium` | `structure` | default | Matches hooks.slack.com incoming webhook URL | `hooks.slack.com/services/T/B/X` |
| `discord.bot_token` | Discord | `High` | `structure` | default | Matches 3-segment Discord bot token shape | `<b64>.<6 chars>.<27 chars>` |
| `discord.webhook` | Discord | `Medium` | `structure` | default | Matches discord.com/api/webhooks URL | `discord.com/api/webhooks/<id>/<tok>` |
| `telegram.bot_token` | Telegram | `High` | `pattern` | default | Matches numeric bot id colon 35-char secret | `<digits>:AA<33 chars>` |
| `twilio.api_key` | Twilio | `High` | `pattern` | default | Matches SK/AC 32-hex Twilio credential | `SK<32 hex>` |
| `sendgrid.api_key` | SendGrid | `High` | `pattern` | default | Matches SG. two-segment SendGrid key | `SG.<22 chars>.<43 chars>` |
| `mailgun.api_key` | Mailgun | `High` | `pattern` | default | Matches key-<32 hex> Mailgun credential | `key-<32 hex>` |
| `shopify.token` | Shopify | `High` | `pattern` | default | Matches shpat_/shpss_/shpca_ token prefix | `shpat_<32 hex>` |
| `cloudflare.api_token` | Cloudflare | `High` | `context` | default | Assigned 40-char token near cloudflare keyword | `CF_API_TOKEN=<40 alnum>` |
| `digitalocean.token` | DigitalOcean | `High` | `pattern` | default | Matches dop_v1_/doo_v1_/dor_v1_ prefix | `dop_v1_<64 hex>` |
| `datadog.api_key` | Datadog | `Medium` | `context` | default | 32-hex key assigned near dd/datadog keyword | `DD_API_KEY=<32 hex>` |
| `sentry.dsn` | Sentry | `Medium` | `structure` | default | Matches https://<key>@sentry.io/<project> DSN | `https://<hex>@o1.ingest.sentry.io/1` |
| `vault.token` | HashiCorp Vault | `Critical` | `pattern` | default | Matches hvs./hvb. HashiCorp Vault token | `hvs.<24+ chars>` |
| `docker.auth_json` | Docker | `High` | `structure` | default | Contains base64 auth entry inside auths JSON | `"auth":"<base64>"` |
| `openai.api_key` | OpenAI | `High` | `pattern` | default | Matches sk-proj- / sk- OpenAI key shape | `sk-proj-<40+ alnum>` |
| `anthropic.api_key` | Anthropic | `High` | `pattern` | default | Matches sk-ant- API key prefix | `sk-ant-<40+ alnum>` |
| `huggingface.token` | Hugging Face | `High` | `pattern` | default | Matches hf_ access token prefix | `hf_<34 alnum>` |
| `crypto.private_key_block` | PEM / SSH / PGP | `Critical` | `structure` | default | Matched BEGIN..END private key block | `-----BEGIN PRIVATE KEY-----` |
| `uri.db_connection` | Database URI | `Critical` | `structure` | default | postgres/mysql/mongodb/redis URI embeds password | `postgres://user:<pw>@host/db` |
| `uri.basic_auth` | Basic Auth URL | `Medium` | `structure` | default | URL contains embedded user:pass@ authority | `https://user:<pw>@example.internal` |
| `auth.jwt` | JWT | `Medium` | `structure` | default | Three base64url segments starting with eyJ | `eyJ... . eyJ... . sig` |
| `auth.bearer_or_generic` | Bearer / Generic | `Medium` | `context` | default | Bearer header, secret assignment, or high entropy | `Authorization: Bearer <token>` |
| `pii.email` | PII (Email) | `Low` | `pattern` | opt-in | Email address pattern (PII pack enabled) | `user@example.invalid` |
| `pii.phone` | PII (Phone) | `Low` | `pattern` | opt-in | International/local phone digits (PII pack enabled) | `+1-555-0100` |
| `pii.card_luhn` | PII (Payment Card) | `High` | `validator` | opt-in | 13–19 digit number passes Luhn checksum | `4111-1111-1111-1111` |
| `pii.iban` | PII (IBAN) | `Medium` | `pattern` | opt-in | Matches ISO 13616 IBAN format | `DE89370400440532013000` |
| `pii.aadhaar` | PII (Aadhaar) | `High` | `validator` | opt-in | 12-digit number passes Verhoeff checksum | `2341 2341 2346` |
| `pii.pan` | PII (PAN) | `Medium` | `pattern` | opt-in | Matches Indian PAN AAAAA9999A structure | `ABCDE1234F` |
