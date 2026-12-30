const button = document.querySelector("#toggle");
const hint = document.querySelector("#hint");
async function init() {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  const url = new URL(tab.url);
  if (!["https:", "http:"].includes(url.protocol) ||
      ["chromewebstore.google.com", "microsoftedge.microsoft.com"].includes(url.hostname)) {
    throw new Error("Unsupported");
  }
  document.querySelector("#host").textContent = url.hostname;
  const grant = { origins: [url.protocol + "//" + url.hostname + "/*"] };
  let on = false;
  async function refresh() {
    on = await chrome.permissions.contains(grant);
    button.textContent = on ? "Tắt trên trang này" : "Bật trên trang này";
    button.disabled = false;
  }
  button.onclick = async () => {
    button.disabled = true;
    try {
      const changed = on ? await chrome.permissions.remove(grant) : await chrome.permissions.request(grant);
      hint.textContent = !changed ? "Giữ nguyên lựa chọn." :
        on ? "Đã tắt trên trang này." : "Đã bật. Thử chuyển sang tab khác rồi quay lại.";
    } catch {
      hint.textContent = "Trình duyệt không cho phép thay đổi quyền.";
    } finally {
      await refresh();
    }
  };
  await refresh();
}
init().catch(() => {
  button.textContent = "Trang không hỗ trợ";
  hint.textContent = "Mở một trang web HTTP hoặc HTTPS thông thường rồi thử lại.";
});
