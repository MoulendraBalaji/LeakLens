import '../severity.dart';
import 'rule.dart';

/// The default, ordered rule catalogue.
///
/// Rules are data. Adding a detector means adding a [DetectionRule] here and a
/// matching fixture in the engine tests; no engine code changes are required.
final List<DetectionRule>
builtinRules = List<DetectionRule>.unmodifiable(<DetectionRule>[
  RegexRule(
    id: 'aws.access_key_id',
    name: 'AWS Access Key ID',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bAKIA[0-9A-Z]{16}\b'),
    explanation:
        'Grants programmatic access to AWS services. Attackers can provision '
        'rogue EC2 instances, exfiltrate private S3 data, or compromise '
        'cloud IAM.',
    mitigation:
        '1. Revoke the key immediately in the AWS IAM console.\n'
        '2. Rotate credentials across deployed services.\n'
        '3. Add .env and credentials files to .gitignore.',
  ),
  RegexRule(
    id: 'aws.secret_access_key',
    name: 'AWS Secret Access Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(
      r'''(?:aws_secret_access_key|aws_secret_key|secret_access_key|aws_secret)\s*[:=]\s*['"]?([A-Za-z0-9/+=]{40})['"]?''',
      caseSensitive: false,
    ),
    captureGroup: 1,
    explanation:
        'Paired with an AWS Key ID to sign API calls. A leak exposes root or '
        'delegated cloud infrastructure to automated scrapers.',
    mitigation:
        '1. Revoke the key immediately in the AWS IAM console.\n'
        '2. Rotate credentials across deployed services.\n'
        '3. Audit CloudTrail for unexpected API calls.',
  ),
  RegexRule(
    id: 'github.token',
    name: 'GitHub Personal Access Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(
      r'\b(?:ghp_[a-zA-Z0-9]{36,40}|github_pat_[a-zA-Z0-9_]{20,85}|gho_[a-zA-Z0-9]{36,40}|ghu_[a-zA-Z0-9]{36,40}|ghs_[a-zA-Z0-9]{36,40}|ghr_[a-zA-Z0-9]{36,40})\b',
    ),
    explanation:
        'Authorizes repository write access, git pushes, actions workflows, '
        'or organization secrets. Enables supply-chain tampering and code '
        'extraction.',
    mitigation:
        '1. Revoke the token under GitHub Settings > Developer settings > '
        'Personal access tokens.\n'
        '2. Invalidate active GitHub Actions secrets.\n'
        '3. Review repository audit logs.',
  ),
  RegexRule(
    id: 'google.api_key',
    name: 'Google API Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bAIza[0-9A-Za-z\-_]{34,35}\b'),
    explanation:
        'Authorizes Google Cloud, Maps, or Firebase APIs. Can incur unlimited '
        'billing charges or expose private Firebase databases.',
    mitigation:
        '1. Delete or restrict the key in Google Cloud Console.\n'
        '2. Apply API and HTTP-referrer restrictions.\n'
        '3. Review billing for unexpected usage.',
  ),
  RegexRule(
    id: 'slack.token',
    name: 'Slack Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bxox[baprs]-[0-9a-zA-Z]{10,48}\b'),
    explanation:
        'Grants access to internal team communications, private channels, '
        'file uploads, and bot webhooks. High risk of social engineering or '
        'corporate data leak.',
    mitigation:
        '1. Invalidate the token in Slack App Management.\n'
        '2. Check workspace audit logs for anomalous bot calls.',
  ),
  RegexRule(
    id: 'stripe.secret_key',
    name: 'Stripe Secret Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\b(?:sk_live|rk_live|sk_test)_[0-9a-zA-Z]{24,99}\b'),
    explanation:
        'Unrestricted access to a Stripe merchant account. Attackers can '
        'issue unauthorized refunds, drain payouts, or siphon customer '
        'payment records.',
    mitigation:
        '1. Roll the API key in Stripe Dashboard > Developers > API keys.\n'
        '2. Check recent events for suspicious charges.\n'
        '3. Keep secret keys server-side only.',
  ),
  RegexRule(
    id: 'stripe.publishable_key',
    name: 'Stripe Publishable Key',
    severity: Severity.medium,
    priority: 100,
    pattern: RegExp(r'\b(?:pk_live|pk_test)_[0-9a-zA-Z]{24,99}\b'),
    explanation:
        'Client-side publishable key. Low direct threat, but should not be '
        'bundled in backend repositories or logs with customer data.',
    mitigation:
        '1. Confirm the key is only used in client-side code.\n'
        '2. Remove it from logs and server-side repositories.',
  ),
  PemBlockRule(
    id: 'private_key.pem',
    name: 'Private Key Block',
    severity: Severity.high,
    priority: 95,
    pattern: RegExp(
      r'-----BEGIN (?:[A-Z0-9_]+ )?PRIVATE KEY-----([\s\S]*?)-----END (?:[A-Z0-9_]+ )?PRIVATE KEY-----',
    ),
    explanation:
        'Cryptographic private key (RSA/EC/SSH). Allows decrypting encrypted '
        'traffic, forging TLS sessions, or obtaining root SSH access.',
    mitigation:
        '1. Delete the compromised private key immediately.\n'
        '2. Generate a new keypair (ssh-keygen or openssl).\n'
        '3. Replace the public key across all authorized servers.',
  ),
  RegexRule(
    id: 'jwt.token',
    name: 'JSON Web Token (JWT)',
    severity: Severity.high,
    priority: 90,
    pattern: RegExp(
      r'\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b',
    ),
    explanation:
        'Session or bearer token containing signed user claims. If active, '
        'grants authenticated access to a user account without credentials.',
    mitigation:
        '1. Invalidate the token or rotate the signing secret.\n'
        '2. Review sessions and API logs for misuse.',
  ),
  ConnectionUriRule(
    id: 'database.password',
    name: 'Database Password',
    severity: Severity.high,
    priority: 90,
    pattern: RegExp(
      r'\b(?:postgres|postgresql|mysql|mongodb|redis|mssql|oracle|sqlite|amqp|rediss)(?:\+[a-z0-9]+)?://\S+',
      caseSensitive: false,
    ),
    explanation:
        'Live database connection URI with embedded credentials. Grants '
        'direct read/write access to production records and schemas.',
    mitigation:
        '1. Rotate the database password immediately.\n'
        '2. Restrict network access to the database.\n'
        '3. Move credentials to a secrets manager.',
  ),
  RegexRule(
    id: 'http.bearer',
    name: 'Bearer Token',
    severity: Severity.high,
    priority: 80,
    pattern: RegExp(
      r'''(?:bearer|authorization:\s*bearer)\s+([a-zA-Z0-9_\-\.]{24,})''',
      caseSensitive: false,
    ),
    captureGroup: 1,
    minRuneLength: 24,
    explanation:
        'Bearer authorization token. Transmitted in HTTP headers to bypass '
        'login prompts; grants the caller identity if intercepted.',
    mitigation:
        '1. Revoke the token at the issuing service.\n'
        '2. Rotate any dependent credentials.\n'
        '3. Remove the header from logs and screenshots.',
  ),
  RegexRule(
    id: 'openai.api_key',
    name: 'OpenAI API Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(
      r'\b(?:sk-proj-[A-Za-z0-9_-]{40,}|sk-svcacct-[A-Za-z0-9_-]{40,}|sk-[A-Za-z0-9]{48})\b',
    ),
    explanation:
        'Authorizes OpenAI API calls billed to the project owner. A leaked key '
        'can be used to exhaust quota, exfiltrate fine-tuning data, or abuse '
        'organization models.',
    mitigation:
        '1. Revoke the key at platform.openai.com > API keys.\n'
        '2. Rotate the key in every deployed service.\n'
        '3. Review usage for unexpected spend.',
  ),
  RegexRule(
    id: 'anthropic.api_key',
    name: 'Anthropic API Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bsk-ant-[A-Za-z0-9_-]{20,}\b'),
    explanation:
        'Authorizes Anthropic API calls billed to the workspace. Leaked keys '
        'allow unauthorized model usage and access to prompt/response data.',
    mitigation:
        '1. Revoke the key in the Anthropic Console.\n'
        '2. Issue a replacement key for each environment.\n'
        '3. Audit usage for anomalous requests.',
  ),
  RegexRule(
    id: 'azure.storage_key',
    name: 'Azure Storage Account Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(
      r'''(?:AccountKey|account_key)\s*=\s*([A-Za-z0-9+/=]{40,})''',
      caseSensitive: false,
    ),
    captureGroup: 1,
    explanation:
        'Full control of an Azure Storage account. Attackers can read, '
        'overwrite, or delete blobs, queues, tables, and file shares.',
    mitigation:
        '1. Rotate the key in the Azure portal storage account settings.\n'
        '2. Prefer managed identities or SAS tokens over account keys.\n'
        '3. Review storage access logs for unexpected reads.',
  ),
  RegexRule(
    id: 'twilio.api_key',
    name: 'Twilio API Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bSK[0-9a-fA-F]{32}\b'),
    explanation:
        'Authorizes Twilio messaging and voice APIs. A leaked key can send '
        'premium-rate SMS, place calls, or enumerate account data.',
    mitigation:
        '1. Delete the key in the Twilio Console.\n'
        '2. Rotate credentials in every deployed service.\n'
        '3. Review billing and message logs.',
  ),
  RegexRule(
    id: 'sendgrid.api_key',
    name: 'SendGrid API Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bSG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}\b'),
    explanation:
        'Authorizes email sending and account management. A leaked key can '
        'be used for phishing, spam, or suppression-list exfiltration.',
    mitigation:
        '1. Delete the key in SendGrid Settings > API Keys.\n'
        '2. Rotate the key used by production services.\n'
        '3. Review recent email activity for abuse.',
  ),
  RegexRule(
    id: 'npm.token',
    name: 'npm Access Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bnpm_[A-Za-z0-9]{36}\b'),
    explanation:
        'Authorizes publishing to npm packages owned by the account. Enables '
        'supply-chain attacks through malicious package releases.',
    mitigation:
        '1. Revoke the token at npmjs.com > Access Tokens.\n'
        '2. Audit recent package versions and publish events.\n'
        '3. Enable two-factor authentication for maintainers.',
  ),
  RegexRule(
    id: 'pypi.token',
    name: 'PyPI API Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bpypi-[A-Za-z0-9_-]{50,}\b'),
    explanation:
        'Authorizes publishing to PyPI projects. A leaked token allows an '
        'attacker to ship a malicious release to downstream users.',
    mitigation:
        '1. Revoke the token in PyPI account settings.\n'
        '2. Audit recent releases and maintainers.\n'
        '3. Scope new tokens to a single project.',
  ),
  RegexRule(
    id: 'gitlab.token',
    name: 'GitLab Personal Access Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bglpat-[A-Za-z0-9_-]{20,}\b'),
    explanation:
        'Authorizes GitLab API access with the scopes of the issuing user. '
        'Can expose private repositories, CI variables, and pipelines.',
    mitigation:
        '1. Revoke the token under GitLab User Settings > Access Tokens.\n'
        '2. Rotate CI/CD variables that used it.\n'
        '3. Review audit events for repository access.',
  ),
  RegexRule(
    id: 'discord.webhook',
    name: 'Discord Webhook URL',
    severity: Severity.high,
    priority: 95,
    pattern: RegExp(
      r'https://(?:discord|discordapp)\.com/api/webhooks/\d{17,20}/[A-Za-z0-9_-]{50,}',
    ),
    explanation:
        'Anyone holding the webhook URL can post messages into the channel. '
        'Commonly abused for phishing, spam, and data exfiltration.',
    mitigation:
        '1. Delete the webhook in Discord channel settings.\n'
        '2. Rotate any bot tokens used by the integration.\n'
        '3. Review recent channel messages for abuse.',
  ),
  RegexRule(
    id: 'telegram.bot_token',
    name: 'Telegram Bot Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\b\d{8,10}:[A-Za-z0-9_-]{35}\b'),
    explanation:
        'Full control of a Telegram bot. Attackers can read messages, send '
        'messages to users, and modify bot commands or webhooks.',
    mitigation:
        '1. Revoke the token with BotFather (/revoke).\n'
        '2. Update every deployed instance with the new token.\n'
        '3. Review bot activity and webhook configuration.',
  ),
  RegexRule(
    id: 'shopify.access_token',
    name: 'Shopify Admin Access Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bshpat_[0-9a-fA-F]{32}\b'),
    explanation:
        'Authorizes the Shopify Admin API. A leaked token can read customer '
        'data, modify orders, and change store configuration.',
    mitigation:
        '1. Revoke the token in the Shopify admin app settings.\n'
        '2. Install a replacement token with minimal scopes.\n'
        '3. Review order and customer access logs.',
  ),
  RegexRule(
    id: 'digitalocean.token',
    name: 'DigitalOcean API Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bdop_v1_[0-9a-fA-F]{64}\b'),
    explanation:
        'Authorizes the DigitalOcean API. Attackers can create billable '
        'resources, read snapshots, or destroy Droplets and databases.',
    mitigation:
        '1. Revoke the token in the DigitalOcean control panel.\n'
        '2. Issue a scoped replacement token.\n'
        '3. Review billing and activity logs.',
  ),
  RegexRule(
    id: 'huggingface.token',
    name: 'Hugging Face Access Token',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bhf_[A-Za-z0-9]{34,}\b'),
    explanation:
        'Authorizes Hugging Face Hub access. Can expose private models and '
        'datasets, or allow publishing changes to owned repositories.',
    mitigation:
        '1. Revoke the token in Hugging Face account settings.\n'
        '2. Issue a fine-grained replacement token.\n'
        '3. Review repository access and download history.',
  ),
  RegexRule(
    id: 'groq.api_key',
    name: 'Groq API Key',
    severity: Severity.high,
    priority: 100,
    pattern: RegExp(r'\bgsk_[A-Za-z0-9]{52}\b'),
    explanation:
        'Authorizes Groq inference APIs billed to the account owner. Leaked '
        'keys can be used to exhaust quota or access organization models.',
    mitigation:
        '1. Revoke the key in the Groq console.\n'
        '2. Rotate the key in every deployed service.\n'
        '3. Review usage for unexpected spend.',
  ),
  EnvEntropyRule(
    id: 'env.high_entropy',
    name: 'High-Entropy Secret',
    severity: Severity.medium,
    priority: 10,
    linePattern: RegExp(
      r'''^\s*(?:export\s+)?([A-Za-z0-9_]+)\s*[:=]\s*(?:["']([^"'\r\n]+)["']|([^\r\n\s]+))''',
      multiLine: true,
    ),
    sensitiveSegments: const <String>{
      'SECRET',
      'KEY',
      'TOKEN',
      'PASSWORD',
      'PASSWD',
      'AUTH',
      'PRIVATE',
      'CREDENTIAL',
      'APIKEY',
      'ACCESS',
      'CLIENT',
    },
    excludedValues: const <String>{
      'true',
      'false',
      'null',
      'none',
      'production',
      'development',
      'staging',
      'localhost',
    },
    explanation:
        'Secret environment variable with high character randomness. '
        'Characteristic of generated API tokens or production master '
        'passwords.',
    mitigation:
        '1. Invalidate or rotate the exposed secret immediately.\n'
        '2. Scrub git history with git-filter-repo if already committed.\n'
        '3. Remove the value from shell history and logs.',
  ),
]);
