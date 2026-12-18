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
      const s = data.extracted_summary || {};

      const techLi = document.createElement("li");
      techLi.style.background = "#F7EFF0";
      techLi.innerHTML = `<strong>Движок проверки: Rust OSINT + ML + Gemini</strong>
        <div style="margin-top:4px;line-height:1.45;">
          Источник: LIVE_RUST_API (Render)<br>
          Риск покупателя: ${Math.round(data.buyer_risk_score ?? data.risk_score ?? (100 - score))} / 100<br>
          Риск продавца: ${Math.round(data.seller_risk_score ?? 0)} / 100
        </div>`;
      reasonsList.appendChild(techLi);

      const metaItems = [];
      if (s.registrable_domain || s.seller_name) metaItems.push(`Домен / продавец: ${s.registrable_domain || s.seller_name}`);
      if (s.normalized_url) metaItems.push(`URL: ${s.normalized_url}`);
      if (s.platform || data.platform) metaItems.push(`Площадка: ${s.platform || data.platform}`);
      if (s.fetch_status) metaItems.push(`HTTP-статус: ${s.fetch_status}`);
      if (typeof s.is_https === "boolean") metaItems.push(`SSL / HTTPS: ${s.is_https ? "Защищено" : "Нет HTTPS"}`);
      if (s.domain_age_days != null) metaItems.push(`Возраст домена (RDAP): ${s.domain_age_days} дн.`);
      if (s.ip_address) metaItems.push(`IP сервера: ${s.ip_address}`);
      if (s.ip_country) metaItems.push(`Страна сервера: ${s.ip_country}`);
      if (s.reviews_count != null || s.rating != null) {
        metaItems.push(`Отзывы: ${s.reviews_count ?? 0}, рейтинг: ${s.rating ?? "—"}/5`);
      }
      if (metaItems.length > 0) {
        const metaLi = document.createElement("li");
        metaLi.style.background = "#FFFFFF";
        metaLi.style.border = "1px solid #EAE3E1";
        metaLi.innerHTML = `<strong>Техническая сводка (OSINT)</strong><div style="margin-top:4px;line-height:1.45;">${metaItems.join("<br>")}</div>`;
        reasonsList.appendChild(metaLi);
      }

      const appendGroup = (label, items) => {
        if (!items || items.length === 0) return;
        const headerLi = document.createElement("li");
        headerLi.style.background = "transparent";
        headerLi.style.padding = "4px 2px 0";
        headerLi.innerHTML = `<strong style="color:#6B242B;">${label} (${items.length})</strong>`;
        reasonsList.appendChild(headerLi);

        items.forEach((f) => {
          const li = document.createElement("li");
          if (typeof f === "string") {
            li.textContent = f;
          } else {
            const title = f.title_ru || f.title || f.title_en || f.code || "Фактор риска";
            const desc = f.description_ru || f.description || f.description_en || "";
            const src = f.source ? `[${f.source}] ` : "";
            const impact = f.impact != null ? ` (+${f.impact})` : "";
            const strong = document.createElement("strong");
            strong.textContent = src + title + impact;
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
      };

      appendGroup("Риски для покупателя", data.buyer_risks || data.factors || data.reasons || data.risks || []);
      appendGroup("Риски для продавца / площадки", data.seller_risks || []);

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
