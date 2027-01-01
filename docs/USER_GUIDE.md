# DevMonitor 0.3.0

Under General choose Widget (340 px), Narrow (280 px, one column) or Wide (540 px, extra columns when space allows). Maximum auto height controls when scrolling begins. Title on hover hides the title while idle and keeps its drag area. In Ultra, use the Ultra button in the title to return to Detailed.

Drag the title bar to move the widget. The pin toggles always on top. Drag a border to resize. Turn off Fit height to content under General for manual height. The layout button cycles between standard, ultra and detailed modes. In ultra mode, click a name for details. Click the gear for settings.

## Accounts

To sign in using Brave, first open the Brave profile you want. In DevMonitor choose Settings → Accounts and select the unlinked profile, then **Sign in with Brave**. Alternatively use + Account, enter a new nickname and choose the Brave button. Check the account shown on OpenAI's own sign-in page before confirming. Leave the app open during sign-in. If the account is hidden, turn off Hidden in the profile's settings to display it. Windows' default browser remains unchanged. An already linked profile cannot be switched to a different identity. Create a separate profile for that account.

Personal and Secondary are shortcuts for creating profiles. Neither indicates a connection. Click one, choose a unique nickname and authorize in the system browser. Requires the official Windows x64 npm Codex CLI and permission to use the account. The first browser login may take up to three minutes. Each DevMonitor profile has a dedicated home. Do not put credentials or config files in these directories. Reconnect checks the profile's existing sign-in. If a different identity is needed, disconnect and create another profile. Two independently signed-in profiles were observed refreshing on the test host with CLI 0.175.0. The active Desktop account is never used as a fallback.

Windows Credential Manager handles GitHub. Create a fine-grained personal access token with only public read access in GitHub settings. Use a short expiration. In Settings → GitHub open Windows Credential Manager, select Windows Credentials and add a generic credential. Use DevMonitor/GitHub as the address, your GitHub login as username and the token as password. Never enter your GitHub account password. Click Connect. Disconnect deletes this dedicated credential. Revoke the token on GitHub to invalidate it. A changed target username clears the previous target's local dashboard and history and requires reconnection.

Calendar dates are UTC. Weeks begin Monday. Current streak can continue through yesterday if today has no contributions. Longest streak is limited to returned dates. GitHub controls visibility of totals. Private activity details are off by default. Recent commits cover the default branches of up to five contributing repositories. PRs and commit groups are samples.

## Readings and recovery

Percentages indicate remaining allowance. Hover over reset text for exact local time. Use the card menu for pin, hide and refresh. Drag within a pin group to reorder. With a card focused, Alt + Left or Alt + Right moves it within its group. The green dot means connected. A spinner means a refresh is in progress and any displayed reading is cached. The timer icon marks the next reset. Manage hidden accounts, disconnections and removal under Accounts. A disconnected profile retains its cached history. Removing the profile deletes live database rows. Copies in existing exports and backups must be managed separately.

Refreshes are limited to one per 15 seconds manually and at least 60 seconds automatically, or 300 seconds automatically for GitHub. Errors can extend this. Under Synchronization adjust history retention and cached data visibility. Notifications are optional.

Under Appearance, move the opacity slider or use its arrow keys. The release applies the selected 45–100% opacity. The tray menu can restore the 340 px width, toggle ultra-compact mode, and pause or resume automatic sync. Pausing lets idle CLI processes close. A maximum of two fast-refresh profiles retain separate CLI processes between checks while auto-sync is running.

Click the tray icon or press Ctrl + Alt + D to show the window and leave click-through. Tray Exit closes the program. Use About to export numeric history or save and restore the latest local backup. Restore replaces history for matching profiles and most preferences. It cannot restore credentials or deleted accounts. If the database is unreadable, exit and preserve the entire data directory before attempting recovery. Disconnect before uninstalling to remove dedicated credentials.

## Card controls
Select Edit layout beside All to enable dragging. Alt plus Left or Right also works on a focused card. Pinned and unpinned cards move within their own group. Reset cards restores creation order, unhides profiles, clears card styling and removes pins after confirmation. Use the three-dot menu for per-card metrics, rename, refresh or removal. Hiding keeps credentials and history. Removal has a separate confirmation.

### Analytics

Settings → Analytics compares accounts over local calendar dates. Weeks start Monday. Quotas show the last valid reading in each bin. A later future reset after an expired window confirms a change. Token bars count only same-period increases in a measured account lifetime counter with at most two configured polling intervals between samples. A drop starts a new baseline. Rates need five intervals and ten observed minutes. Missing readings stay blank. CSV and JSON export all numeric readings in the selected accounts and dates to the local application directory. Timestamps use Unix seconds. Nicknames are included. Keep exports private.

### Position

Use Settings → Position to select a work-area anchor or Custom for dragging. Snap distance uses logical pixels. Custom offsets are saved per display name. A missing display falls back to an available work area. Use Ctrl+Alt+D or Show DevMonitor from the tray to clear click-through.

### Appearance

Choose Compact, Ultra-compact or Comfortable density independently of dashboard mode. Preview responds to saved controls. Color and numeric fields commit when leaving the field. The Custom base is tinted for text contrast. Mica requests Windows composition with a CSS tint fallback. Acrylic is omitted to avoid dragging and resizing overhead. Restore appearance keeps individual account overrides.

### Notifications

No automatic events are selected on new installations. Select event types and optionally override account thresholds. Low and critical require a downward crossing on current measured readings. Resets require a later window after expiry. Quiet hours use local time, end exclusive. Identical hours disable the quiet interval. The cooldown applies per account and event. Test sends one explicit request. History retains 50 local requests. Windows can suppress delivery.

### GitHub display

Choose Hidden, Daily, Compact or Detailed from GitHub settings. Hiding does not stop sync. Detailed adds UTC Monday week, month, longest streak within the returned calendar, sync age and refresh. Public activity is optional. Private activity stays out of the widget.
