export async function readUsage() {
  const deadline = Date.now() + 5000;
  do {
    if (location.origin !== "https://ai-assistant.responsibleai.arizona.edu"
        || !/^\/home\/?$/.test(location.pathname)) {
      return null;
    }
    const result = usageFromPage();
    if (result) return result;
    await new Promise(resolve => setTimeout(resolve, 200));
  } while (Date.now() < deadline);
  return { status: "unreadable" };

  function usageFromPage() {
    if (!document.body) return null;
    const text = cleanText(document.body.innerText);
    const label = String.raw`\byour\s+usage\b`;
    const labels = text.match(new RegExp(label, "gi")) ?? [];
    if (labels.length > 1) return { status: "multiple_workspaces" };
    if (labels.length === 0) return null;

    const amount = String.raw`((?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\s*\d{1,2})?)`;
    const pair = String.raw`\s*\$?\s*${amount}\s*(?:/|\bof\b)\s*\$?\s*${amount}`;
    const row = new RegExp(String.raw`${label}\s*:?${pair}(?![\d.,%])`, "i");
    const match = text.match(row) ?? adjacentAmounts(new RegExp(`^${pair}\\s*$`, "i"));
    if (!match) return null;

    const [used, allowance] = match.slice(1).map(value => {
      const [whole, fraction = ""] = value.replace(/[,\s]/g, "").split(".");
      return Number(whole + fraction.padEnd(2, "0"));
    });
    if (![used, allowance].every(Number.isSafeInteger)) return null;
    return { status: "usage", usage: { used_cents: used, allowance_cents: allowance } };
  }

  function adjacentAmounts(pair) {
    for (const element of document.querySelectorAll("span, div, p, label, dt")) {
      if (element.getClientRects().length === 0
          || !/^your\s+usage\s*:?$/i.test(cleanText(element.innerText))) continue;
      for (const neighbor of [element.nextElementSibling, element.previousElementSibling]) {
        if (!neighbor || neighbor.getClientRects().length === 0) continue;
        const match = cleanText(neighbor.innerText).match(pair);
        if (match) return match;
      }
    }
    return null;
  }

  function cleanText(text) {
    return text.replace(/\p{Cf}/gu, "").trim();
  }
}
