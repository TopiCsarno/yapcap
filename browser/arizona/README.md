# Arizona dashboard refresh

In YapCap, enable **Arizona AI Assistant** in **Manage providers**. Browser
setup opens in your default browser. To reopen it, select the Arizona three-bar
icon and click **Browser setup**.

- In Firefox 140 or later or a compatible Zen release, click **Install the
  Mozilla-signed extension** and approve the browser prompt. If the browser
  saves the file, choose **Add-ons and themes → gear icon → Install Add-on
  From File** and select the downloaded file or use the path shown on the
  setup page. Install in the profile you use for **Refresh from browser**.
- In Chrome, open `chrome://extensions`, enable **Developer mode**, and choose
  **Load unpacked**. Select the `arizona-chrome` folder shown on the page. If you
  previously loaded the shared `arizona` folder in Chrome, remove that entry
  before loading `arizona-chrome`. Chrome
  keeps the installation in that profile across restarts while the folder
  remains available.

Return to the Arizona provider and choose **Refresh from browser**. The
extension opens the Arizona dashboard. If prompted, sign in with NetID in that
tab. The provider view shows the spending,
allowance, and time from the last read. The panel displays the corresponding
usage bar or percentage while Arizona is selected. If several workspace
balances are visible, consult the dashboard directly.

The refresh expires after five minutes. Use **Cancel refresh** to release the
pending request sooner. If the launch page stays open, check that the extension
is enabled in the opened profile and has access to 127.0.0.1 and the Arizona AI
Assistant site. Keep the browser tab open until the dashboard has loaded. The
extension returns the two displayed amounts over a
temporary local connection. It checks only the tab opened by the refresh and
reads only the Arizona dashboard. YapCap keeps the most recent successful
snapshot in memory until the applet restarts.

## Updating the signed extension

Build the Firefox and Zen submission ZIP from this directory and submit it
as an unlisted desktop add-on in the Mozilla Add-ons Developer Hub.
[Mozilla submission guide](https://extensionworkshop.com/documentation/publish/submitting-an-add-on/#self-distribution)

```sh
python3 -m zipfile -c /tmp/yapcap-arizona-firefox.zip manifest.json launch.js read-usage.js worker.js
```

Keep the Gecko ID and increment the manifest version. Replace the bundled XPI
with the signed file from Mozilla and update the filename in
`src/app/arizona_setup.rs`. Keep the signed archive intact.
