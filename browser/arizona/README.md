# Arizona dashboard refresh

In YapCap, enable **Arizona AI Assistant** in **Manage providers**. Select the
Arizona three-bar icon and click **Browser setup**. YapCap copies the bundled
extension to its local state directory and opens a page with the exact paths
and copy buttons. Load the extension in the browser that YapCap opens by default.

- In Firefox, open `about:debugging#/runtime/this-firefox`, choose **Load
  Temporary Add-on**, and select the `manifest.json` path shown on the page. Firefox
  removes a temporary add-on when it restarts.
- In Chrome, open `chrome://extensions`, enable **Developer mode**, and choose
  **Load unpacked**. Select the extension folder shown on the page.

Return to the Arizona provider and choose **Refresh from browser**. The
extension opens the Arizona dashboard. If prompted, sign in with NetID in that
tab. The provider view shows the spending,
allowance, and time from the last read. The panel displays the corresponding
usage bar or percentage while Arizona is selected. If several workspace
balances are visible, consult the dashboard directly.

The refresh expires after five minutes. Keep the browser tab open until the
dashboard has loaded. The extension returns the two displayed amounts over a
temporary local connection. It checks only the tab opened by the refresh and
reads only the Arizona dashboard. YapCap keeps the most recent successful
snapshot in memory until the applet restarts.
