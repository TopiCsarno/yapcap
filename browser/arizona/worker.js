import { readUsage } from "./read-usage.js";

const dashboard = "https://ai-assistant.responsibleai.arizona.edu/home";
const extension = globalThis.browser ?? chrome;
const pendingRefreshes = extension.storage.session;
const capturing = new Set();

extension.runtime.onMessage.addListener((message, sender) => {
  if (message !== "refresh-arizona" || sender.frameId !== 0 || sender.tab?.id === undefined) return;
  if (!/^http:\/\/127\.0\.0\.1:\d+\/yapcap\/arizona\/[A-Za-z0-9_-]{43}$/.test(sender.url)) return;
  launchDashboard(sender.tab.id, sender.url).catch(() => {});
});

async function launchDashboard(tabId, callback) {
  await pendingRefreshes.set({ [tabId]: { callback, expires: Date.now() + 300_000 } });
  await extension.tabs.update(tabId, { url: dashboard });
}

extension.tabs.onUpdated.addListener((tabId, change, tab) => {
  if (change.status !== "complete" || !tab.url || capturing.has(tabId)) return;
  const url = new URL(tab.url);
  if (url.origin + url.pathname.replace(/\/$/, "") !== dashboard) return;
  capturing.add(tabId);
  returnUsage(tabId).catch(() => {}).finally(() => capturing.delete(tabId));
});

extension.tabs.onRemoved.addListener(tabId => {
  pendingRefreshes.remove(String(tabId)).catch(() => {});
});

async function returnUsage(tabId) {
  const { [tabId]: pending } = await pendingRefreshes.get(String(tabId));
  if (!pending) return;
  if (pending.expires <= Date.now()) {
    await pendingRefreshes.remove(String(tabId));
    return;
  }

  const [{ result }] = await extension.scripting.executeScript({ target: { tabId }, func: readUsage });
  if (!result) return;
  await fetch(pending.callback, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(result),
    credentials: "omit",
    redirect: "error",
    signal: AbortSignal.timeout(5000),
  });
  await pendingRefreshes.remove(String(tabId));
}
