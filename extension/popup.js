const API_URL = "https://veriflow-backend-rukq.onrender.com/api/v1/public/inspect";

let activeUrl = "";

document.addEventListener("DOMContentLoaded", async () => {
  const urlEl = document.getElementById("currentUrl");
  const checkBtn = document.getElementById("checkBtn");
  const statusMsg = document.getElementById("statusMsg");
  const resultBox = document.getElementById("resultBox");
  const verdictBadge = document.getElementById("verdictBadge");
  const scoreNum = document.getElementById("scoreNum");
  const reasonsList = document.getElementById("reasonsList");

  try {
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
    activeUrl = tab?.url || "";
    urlEl.textContent = activeUrl || "Не удалось получить URL вкладки";
  } catch (e) {
    urlEl.textContent = "Ошибка доступа к вкладке";
  }

  checkBtn.addEventListener("click", async () => {
    if (!activeUrl || !activeUrl.startsWith("http")) {
      statusMsg.hidden = false;
      statusMsg.textContent = "Откройте обычный сайт (http/https) для проверки.";
      return;
    }

    checkBtn.disabled = true;
    statusMsg.hidden = false;
    statusMsg.textContent = "Проверяю сайт через VeriFlow...";
    resultBox.hidden = true;

    try {
      const res = await fetch(API_URL, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ target_input: activeUrl })
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data = await res.json();

      const score = Math.round(data.trust_score ?? (100 - (data.risk_score ?? 50)));
      const verdict = (data.verdict || (score >= 70 ? "SAFE" : score >= 40 ? "CAUTION" : "SCAM")).toUpperCase();

      verdictBadge.textContent = verdict;
      verdictBadge.className = "badge " + (verdict === "SAFE" ? "safe" : verdict === "CAUTION" ? "caution" : "scam");
      scoreNum.textContent = `${score} / 100`;

      reasonsList.innerHTML = "";
      const factors = data.buyer_risks || data.factors || data.reasons || data.risks || [];
      factors.slice(0, 4).forEach((f) => {
        const li = document.createElement("li");
        if (typeof f === "string") {
          li.textContent = f;
        } else {
          const title = f.title_ru || f.title || f.title_en || f.code || "Фактор риска";
          const desc = f.description_ru || f.description || f.description_en || "";
          const strong = document.createElement("strong");
          strong.textContent = title;
          li.appendChild(strong);
          if (desc) {
            const p = document.createElement("div");
            p.style.marginTop = "2px";
            p.textContent = desc;
            li.appendChild(p);
          }
        }
        reasonsList.appendChild(li);
      });
      if (reasonsList.children.length === 0) {
        const li = document.createElement("li");
        li.textContent = "Проверка завершена.";
        reasonsList.appendChild(li);
      }

      statusMsg.hidden = true;
      resultBox.hidden = false;
    } catch (err) {
      statusMsg.hidden = false;
      statusMsg.textContent = "Ошибка соединения с сервером. Попробуйте ещё раз.";
    } finally {
      checkBtn.disabled = false;
    }
  });
});
