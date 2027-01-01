# Authentication

## Codex

Use the official x64 Windows npm installation of Codex. App-server must support managed ChatGPT login, account reads and keyring storage. The checked schema came from CLI 0.175.0. Explicitly creating a profile starts an app-owned process with a fresh UUID home, cleaned environment, suppressed stderr, disabled analytics and required OS keyring mode. Existing auth files and configuration files in that profile are rejected. The default Codex home is never selected. No Desktop login, token or conversation is imported.

The server handles the browser flow and callback. DevMonitor opens only an HTTPS authorization URL on auth.openai.com in the system browser. It matches the login completion ID before reading identity. On reconnect the server can refresh the same managed profile. The returned user ID and workspace name bind the profile. Missing IDs, changed identities and duplicate bindings are rejected. The workspace name is not guaranteed to be a stable workspace identifier.

Disconnect invokes the documented account logout request only inside the dedicated home. Failed cleanup retains the profile. A disconnected card can show its own old readings as cached. Remove separately to delete the profile and database history. Three different live user IDs were confirmed during the Brave sign-in test. For an unlinked profile, the Brave action sends the verified authorization URL as one argument to the installed Brave executable. It accepts no path from the webview, does not select or read browser data, and will not fall back to Chrome. Automatic and manual usage refreshes never launch a browser. OpenAI's [terms](https://openai.com/policies/terms-of-use/) apply, including the relevant minimum age and guardian permission.

## GitHub

The [GitHub GraphQL guide](https://docs.github.com/en/graphql/guides/forming-calls-with-graphql) describes fine-grained tokens with public repository read access. DevMonitor uses a user-managed token to avoid embedding an OAuth client or a client secret. See [setup instructions](USER_GUIDE.md). Only the generic Windows credential named `DevMonitor/GitHub` is read. No credential enumeration, developer CLI tokens or environment secrets are used. The username in settings is the target. GitHub's viewer ID and the target node ID bind the connection. Private details are off by default. The credential should have only the necessary read permissions. The app does not grant permissions or verify the owner's complete token permission list.

Reconnect after renewing the credential. Disconnect removes this specific local credential. GitHub revocation is a separate step. Changing targets clears the old dashboard and live history after confirmation. Never send secrets to support or paste them into a nickname.

## Other providers

Claude Desktop, Claude Code and Google Antigravity have informational entries with no active credentials or usage retrieval. See the [feasibility report](PROVIDER_FEASIBILITY_REPORT.md).
