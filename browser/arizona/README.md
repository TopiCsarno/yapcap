# Arizona dashboard refresh

In YapCap, enable **Arizona AI Assistant** in **Manage providers**. Select the
Arizona three-bar icon and click **Browser setup**. YapCap copies the bundled
extension to its local state directory and opens a page with the exact paths
and copy buttons. Load the extension in the browser that YapCap opens by default.

- For a persistent installation in Firefox 140 or later, remove any temporary
  YapCap extension first. Use **Add-ons and themes → gear icon → Install Add-on
  From File** and select the Mozilla-signed `.xpi`. To prepare an unlisted
  signing submission, run the following from this directory and upload the ZIP
  through the [Mozilla Add-ons Developer Hub](https://addons.mozilla.org/developers/).
  Download the signed XPI after Mozilla accepts the submission.

  ```sh
  python3 -m zipfile -c /tmp/yapcap-arizona-firefox.zip manifest.json launch.js read-usage.js worker.js
  ```

- For temporary use in Firefox, open `about:debugging#/runtime/this-firefox`, choose **Load
  Temporary Add-on**, and select the `manifest.json` path shown on the page. Firefox
  removes a temporary add-on when it restarts.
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
