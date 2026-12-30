// No key listener, tab-content read or network traffic. The browser switches
// tabs. The isolated script animates only the newly visible, opted-in origin.
const byWindow = new Map();
function reveal(direction, requestedOrigin, at) {
  if (location.origin !== requestedOrigin || document.hidden || document.fullscreenElement ||
      Date.now() - at > 290 || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const root = document.documentElement;
  if (!root || typeof root.animate !== "function") return;
  const old = globalThis.luuLySlide;
  if (old) old.cancel();
  const style = getComputedStyle(root);
  if (style.translate !== "none" || style.transform !== "none") return;
  const x = direction * Math.min(68, innerWidth * 0.055);
  const animation = root.animate([{translate: x + "px 0"}, {translate:"0px 0"}], {
    duration: 210, easing:"cubic-bezier(.18,.86,.29,1)"
  });
  globalThis.luuLySlide = animation;
  animation.onfinish = animation.oncancel = () => {
    if (globalThis.luuLySlide === animation) delete globalThis.luuLySlide;
  };
}
async function activated({ tabId, windowId }) {
  const event = { at: Date.now() };
  const previous = byWindow.get(windowId);
  byWindow.set(windowId, event);
  const tab = await chrome.tabs.get(tabId);
  if (byWindow.get(windowId) !== event || !tab.active) return;
  event.index = tab.index;
  if (!tab.url || !/^https?:/.test(tab.url)) return;
  const url = new URL(tab.url);
  // activeTab alone must not enable motion. Verify a persistent site grant.
  const site = url.protocol + "//" + url.hostname + "/*";
  const grants = await chrome.permissions.getAll();
  if (!grants.origins.includes(site) || byWindow.get(windowId) !== event) return;
  const direction = previous && previous.index > tab.index ? -1 : 1;
  await chrome.scripting.executeScript({
    target: { tabId }, func: reveal, args: [direction, url.origin, event.at]
  });
}
chrome.tabs.onActivated.addListener(e => {
  // Tabs may close or lose access during activation. No retries on another page.
  activated(e).catch(() => {});
});
chrome.windows.onRemoved.addListener(id => byWindow.delete(id));
