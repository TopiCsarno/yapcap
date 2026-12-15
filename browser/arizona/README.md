# Arizona AI Assistant browser extension

## Set up the extension

In YapCap, turn on **Arizona AI Assistant** under **Manage providers**. Setup
opens in your default browser. To open it again, select Arizona's three-bar
icon and click **Browser setup**.

- **Firefox 140 or later and compatible Zen releases** — Click **Install the
  Mozilla-signed extension**, then approve the browser prompt. If the file
  downloads, open **Add-ons and themes** and choose **Install Add-on From File**
  from the gear menu.
- **Temporary Firefox setup** — Open `about:debugging#/runtime/this-firefox`,
  choose **Load Temporary Add-on**, and select the `manifest.json` path shown
  under **Load temporarily in Firefox**. Firefox removes the add-on on restart.
- **Chrome** — Open `chrome://extensions`, turn on **Developer mode**, and
  select **Load unpacked**. Choose the `arizona-chrome` folder shown on the setup
  page. If Chrome has an older YapCap extension loaded from the `arizona`
  folder, remove that entry first.

## Refresh your usage

In YapCap, select Arizona and click **Refresh from browser**. Sign in with
NetID if prompted and leave the dashboard tab open until YapCap shows your
spending, allowance, and last refresh time. The extension sends the two
displayed amounts to YapCap on your computer. The panel shows Arizona usage
while Arizona is selected. YapCap keeps the last reading in memory until it
restarts.

If the launch page stays open, check that the extension is enabled in that
browser profile and has access to `127.0.0.1` and the Arizona AI Assistant site.
You can click **Cancel refresh** and try again. A pending refresh expires after
five minutes. If the dashboard shows multiple workspace balances, check the
relevant balance directly in the dashboard.
