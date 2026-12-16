if (document.getElementById("yapcap-arizona-refresh")) {
  const extension = globalThis.browser ?? chrome;
  extension.runtime.sendMessage("refresh-arizona").catch(() => {});
}
