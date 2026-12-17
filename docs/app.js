(function () {
  "use strict";

  const AUTH_SESSION_KEY = "veriflow_docs_auth_ok";
  const AUTH_HASH = "d1a0006506ca4f4faae1b1a2962702daef92e7db1a7e56d38c3c2b020b74ba9b";
  const ALLOWED_HOSTS = new Set(["cilanim.github.io", "localhost", "127.0.0.1", ""]);

  async function sha256Hex(str) {
    const buf = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(str));
    return Array.from(new Uint8Array(buf))
      .map((b) => b.toString(16).padStart(2, "0"))
      .join("");
  }

  function replaceMetadataOnTheft() {
    document.title = "Protected Build — VeriFlow Original (cilanim.github.io/veriflow-rust)";
    const setMeta = (selector, attr, val) => {
      const el = document.querySelector(selector);
      if (el) el.setAttribute(attr, val);
    };
    setMeta('meta[name="description"]', "content", "Unauthorized copy detected. Original VeriFlow: https://cilanim.github.io/veriflow-rust/");
    setMeta('meta[name="author"]', "content", "VeriFlow Original — CilaNim/veriflow-rust");
    setMeta('meta[property="og:title"]', "content", "Unauthorized Copy — VeriFlow Original");
    setMeta('meta[property="og:description"]', "content", "Original project: https://cilanim.github.io/veriflow-rust/");
    setMeta('meta[property="og:url"]', "content", "https://cilanim.github.io/veriflow-rust/");
  }

  function lockAuthGate() {
    const gate = document.getElementById("auth-gate");
    const input = document.getElementById("auth-input");
    const err = document.getElementById("auth-error");
    if (!gate) return;
    gate.classList.remove("is-unlocked");
    if (input) {
      input.value = "";
      input.focus();
    }
    if (err) err.hidden = true;
  }

  function initAuthGate() {
    const gate = document.getElementById("auth-gate");
    if (!gate) return;

    const host = (window.location.hostname || "").toLowerCase();
    if (!ALLOWED_HOSTS.has(host)) {
      replaceMetadataOnTheft();
      const titleEl = document.getElementById("auth-title");
      const descEl = document.getElementById("auth-desc");
      const formEl = document.getElementById("auth-form");
      if (titleEl) titleEl.textContent = "Доступ заблокирован";
      if (descEl) {
        descEl.innerHTML = 'Обнаружена неавторизованная копия. Оригинал: <a href="https://cilanim.github.io/veriflow-rust/" style="color:#6B242B;font-weight:700;">cilanim.github.io/veriflow-rust</a>';
      }
      if (formEl) formEl.hidden = true;
      return;
    }

    const form = document.getElementById("auth-form");
    const input = document.getElementById("auth-input");
    const err = document.getElementById("auth-error");
    if (!form || !input) return;

    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      const val = input.value || "";
      const hex = await sha256Hex(val);
      if (hex === AUTH_HASH) {
        gate.classList.add("is-unlocked");
        if (err) err.hidden = true;
      } else {
        if (err) err.hidden = false;
        input.value = "";
        input.focus();
      }
    });

    window.addEventListener("pagehide", lockAuthGate);
    window.addEventListener("beforeunload", lockAuthGate);
    document.addEventListener("visibilitychange", () => {
      if (document.visibilityState === "hidden") {
        lockAuthGate();
      }
    });
  }

  initAuthGate();

  const LANG_KEY = "veriflow_docs_lang";
  const ROLE_SESSION_KEY = "veriflow_docs_visit_role";
  const CHECKLIST_KEY = "veriflow_docs_checklist";
  const HISTORY_KEY = "veriflow_docs_buyer_history";
  const COMPLAINTS_KEY = "veriflow_docs_complaints";
  const ORDERS_KEY = "veriflow_docs_seller_orders";
  const LOGS_KEY = "veriflow_docs_audit_logs";
  const TRUSTED_IPS_KEY = "veriflow_docs_trusted_ips";
  const SELLER_AUTH_KEY = "veriflow_docs_seller_auth";
  const RENDER_API_BASE = "https://veriflow-backend-rukq.onrender.com/api/v1";
  const LOCAL_API_BASE = "http://127.0.0.1:8000/api/v1";
  const SVG_NS = "http://www.w3.org/2000/svg";

  function loadSellerAuth() {
    try {
      const raw = sessionStorage.getItem(SELLER_AUTH_KEY);
      return raw ? JSON.parse(raw) : null;
    } catch (_) {
      return null;
    }
  }

  function saveSellerAuth(auth) {
    try {
      if (auth) sessionStorage.setItem(SELLER_AUTH_KEY, JSON.stringify(auth));
      else sessionStorage.removeItem(SELLER_AUTH_KEY);
    } catch (_) {}
  }

  const state = {
    lang: loadLang(),
    role: loadVisitRole(),
    buyerTab: "buyer-home",
    sellerTab: "seller-overview",
    platform: "instagram",
    detailsOpen: false,
    evidenceOpen: false,
    manualDetailsEdited: false,
    pendingScreenshot: null,
    activeGuideCat: "marketplaces",
    checklist: loadJson(CHECKLIST_KEY, {}),
    history: loadJson(HISTORY_KEY, []),
    complaints: loadJson(COMPLAINTS_KEY, {}),
    currentReport: null,
    orders: loadJson(ORDERS_KEY, []),
    selectedOrderId: null,
    txFilter: "ALL",
    txSearch: "",
    txPeriod: "all",
    txAmountFilter: "all",
    txRiskFilter: "all",
    txPage: 1,
    useLocalBackend: false,
    visitorIp: "—",
    visitorCountry: "—",
    sellerAuth: loadSellerAuth(),
    sellerAuthMode: "login",
    sellerIpChallengeId: null,
    sellerCloudMetrics: null,
    sellerFullSettings: null,
    sellerSettings: {
      checkAll: true,
      autoBlock: true,
      mediumReview: true,
      blockThreshold: 80,
      providerConnected: false,
      webhookConnected: true,
      webhookUrl: "https://api.myshop.kg/webhooks/antifraud",
      merchantApiKey: "",
      webhookSecret: "",
      rules: [
        { code: "GEO_MISMATCH", weight: 25, ru: "Несовпадение ГЕО (карта / IP)", en: "Card & IP Geo Mismatch" },
        { code: "VELOCITY_SPIKE", weight: 35, ru: "Всплеск частоты попыток (10 мин)", en: "Velocity Spike (10m)" },
        { code: "HIGH_AMOUNT_ANOMALY", weight: 25, ru: "Аномально высокая сумма заказа", en: "High Amount Anomaly" },
        { code: "NEW_ACCOUNT_HIGH_RISK", weight: 20, ru: "Новый аккаунт в рисковой категории", en: "New Account High-Risk" },
        { code: "NEW_DEVICE_FOREIGN_IP", weight: 20, ru: "Новое устройство + иностранный IP", en: "New Device Foreign IP" },
        { code: "DISPOSABLE_EMAIL", weight: 20, ru: "Одноразовый email-домен", en: "Disposable Email" },
        { code: "NIGHT_HIGH_TICKET", weight: 15, ru: "Крупный ночной заказ (00–05 ч)", en: "Night High-Ticket" },
      ],
    },
    auditLogs: loadJson(LOGS_KEY, []),
    backendConnected: false,
    trustedIps: loadJson(TRUSTED_IPS_KEY, []),
    activeChallenge: null,
  };

  function getApiBase() {
    return state.useLocalBackend ? LOCAL_API_BASE : RENDER_API_BASE;
  }

  function loadLang() {
    try {
      return localStorage.getItem(LANG_KEY) === "en" ? "en" : "ru";
    } catch (_) {
      return "ru";
    }
  }

  function saveLang(lang) {
    try { localStorage.setItem(LANG_KEY, lang); } catch (_) {}
  }

  function loadVisitRole() {
    try {
      const r = sessionStorage.getItem(ROLE_SESSION_KEY);
      return r === "buyer" || r === "seller" ? r : null;
    } catch (_) {
      return null;
    }
  }

  function saveVisitRole(role) {
    try {
      if (role) sessionStorage.setItem(ROLE_SESSION_KEY, role);
      else sessionStorage.removeItem(ROLE_SESSION_KEY);
    } catch (_) {}
  }

  function loadJson(key, fallback) {
    try {
      const raw = localStorage.getItem(key);
      return raw ? JSON.parse(raw) : fallback;
    } catch (_) {
      return fallback;
    }
  }

  function saveJson(key, val) {
    try { localStorage.setItem(key, JSON.stringify(val)); } catch (_) {}
  }

  function el(tag, className, text) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined && text !== null) node.textContent = String(text);
    return node;
  }

  function svgEl(tag, attrs) {
    const node = document.createElementNS(SVG_NS, tag);
    if (attrs) {
      Object.keys(attrs).forEach((k) => node.setAttribute(k, String(attrs[k])));
    }
    return node;
  }

  function clearNode(node) {
    while (node && node.firstChild) node.removeChild(node.firstChild);
  }

  function logAudit(module, action, details) {
    const now = new Date().toTimeString().slice(0, 8);
    state.auditLogs.unshift({ time: now, module, action, details });
    if (state.auditLogs.length > 30) state.auditLogs.length = 30;
    saveJson(LOGS_KEY, state.auditLogs);
    renderSellerAnalytics();
  }

  /* ================= SVG ICONS ================= */
  function createShieldCheckSvg(size, strokeColor) {
    const svg = svgEl("svg", { width: size, height: size, viewBox: "0 0 24 24", fill: "none" });
    svg.appendChild(svgEl("path", { d: "M12 2.5L4.5 5.8V11.8C4.5 16.5 7.7 20.6 12 22C16.3 20.6 19.5 16.5 19.5 11.8V5.8L12 2.5Z", stroke: strokeColor, "stroke-width": "2", "stroke-linejoin": "round" }));
    svg.appendChild(svgEl("path", { d: "M8.8 12.2L11 14.4L15.4 9.8", stroke: strokeColor, "stroke-width": "2", "stroke-linecap": "round", "stroke-linejoin": "round" }));
    return svg;
  }

  function createBellSvg() {
    const svg = svgEl("svg", { width: 16, height: 16, viewBox: "0 0 24 24", fill: "none" });
    svg.appendChild(svgEl("path", { d: "M15 17H5L6.4 15.6C6.8 15.2 7 14.7 7 14.1V10C7 7.2 9.2 5 12 5C14.8 5 17 7.2 17 10V14.1C17 14.7 17.2 15.2 17.6 15.6L19 17H15ZM10 19C10.5 19.9 11.2 20.5 12 20.5C12.8 20.5 13.5 19.9 14 19", stroke: "#544D4F", "stroke-width": "1.8", "stroke-linecap": "round", "stroke-linejoin": "round" }));
    return svg;
  }

  function createHandbagSvg(size) {
    const svg = svgEl("svg", { width: size, height: size, viewBox: "0 0 64 64", fill: "none" });
    svg.appendChild(svgEl("path", { d: "M22 22V17C22 11.5 26.5 7 32 7C37.5 7 42 11.5 42 17V22", stroke: "#6B242B", "stroke-width": "3.5", "stroke-linecap": "round" }));
    svg.appendChild(svgEl("rect", { x: "12", y: "22", width: "40", height: "32", rx: "8", fill: "#8D3D43", stroke: "#6B242B", "stroke-width": "2.5" }));
    svg.appendChild(svgEl("path", { d: "M12 31C20 35 44 35 52 31", stroke: "#FAF8F7", "stroke-width": "2", "stroke-linecap": "round" }));
    svg.appendChild(svgEl("circle", { cx: "32", cy: "34", r: "3", fill: "#FAF8F7" }));
    return svg;
  }

  function createCrownSvg() {
    const svg = svgEl("svg", { width: 22, height: 22, viewBox: "0 0 24 24", fill: "none" });
    svg.appendChild(svgEl("path", { d: "M3 18L4.5 7L9.5 11.5L12 5L14.5 11.5L19.5 7L21 18H3Z", stroke: "#FAF8F7", "stroke-width": "1.8", "stroke-linejoin": "round" }));
    return svg;
  }

  function createInstagramIcon() {
    const svg = svgEl("svg", { width: 14, height: 14, viewBox: "0 0 24 24", fill: "none" });
    const defs = svgEl("defs");
    const grad = svgEl("linearGradient", { id: "ig-grad", x1: "0%", y1: "100%", x2: "100%", y2: "0%" });
    grad.appendChild(svgEl("stop", { offset: "0%", "stop-color": "#FD5949" }));
    grad.appendChild(svgEl("stop", { offset: "50%", "stop-color": "#D6249F" }));
    grad.appendChild(svgEl("stop", { offset: "100%", "stop-color": "#285AEB" }));
    defs.appendChild(grad);
    svg.appendChild(defs);
    svg.appendChild(svgEl("rect", { x: "2", y: "2", width: "20", height: "20", rx: "6", fill: "url(#ig-grad)" }));
    svg.appendChild(svgEl("circle", { cx: "12", cy: "12", r: "4.2", stroke: "#FFF", "stroke-width": "1.8" }));
    svg.appendChild(svgEl("circle", { cx: "17.3", cy: "6.7", r: "1.2", fill: "#FFF" }));
    return svg;
  }

  function mountStaticIcons() {
    ["gw-logo-slot", "buyer-logo-slot", "seller-logo-slot"].forEach((id) => {
      const slot = document.getElementById(id);
      clearNode(slot);
      slot.appendChild(createShieldCheckSvg(18, "#FFFFFF"));
    });
    ["buyer-bell-btn", "seller-bell-btn"].forEach((id) => {
      const slot = document.getElementById(id);
      clearNode(slot);
      slot.appendChild(createBellSvg());
    });
    const heroIll = document.getElementById("hero-illustration-slot");
    clearNode(heroIll);
    heroIll.appendChild(createHandbagSvg(64));

    const heroShield = document.getElementById("hero-shield-slot");
    clearNode(heroShield);
    heroShield.appendChild(createShieldCheckSvg(22, "#FFFFFF"));

    const blushBag = document.getElementById("blush-bag-slot");
    clearNode(blushBag);
    blushBag.appendChild(createHandbagSvg(24));

    const crown = document.getElementById("pro-crown-slot");
    clearNode(crown);
    crown.appendChild(createCrownSvg());
  }

  /* ================= LIVE BROWSER URL INSPECTION (RDAP + DoH + SIGNALS) ================= */
  const RISKY_TLDS = ["xyz", "top", "shop", "click", "icu", "cfd", "tk", "ml", "buzz", "gq"];
  const SUSPICIOUS_KW = ["free", "promo", "sale", "gift", "bonus", "pay", "verify", "login", "drop", "discount", "crypto", "invest", "confiscat"];
  const TRUSTED_BRANDS = ["ozon.ru", "wildberries.ru", "wildberries.kz", "kaspi.kz", "amazon.com", "apple.com", "steampowered.com", "aliexpress.com", "github.com", "google.com"];
  const DISPOSABLE_DOMAINS = ["tempmail.com", "10minutemail.com", "guerrillamail.com", "mailinator.com", "yopmail.com", "trashmail.com"];

  function isDisposableEmail(email) {
    const clean = (email || "").trim().toLowerCase();
    const at = clean.lastIndexOf("@");
    if (at < 0) return false;
    const domain = clean.slice(at + 1);
    return DISPOSABLE_DOMAINS.some((d) => domain === d || domain.endsWith("." + d));
  }

  function normalizeAndClassifyUrl(raw) {
    const trimmed = (raw || "").trim();
    const isExplicitHttp = /^http:\/\//i.test(trimmed);
    let urlForParse = trimmed;
    let detectedPlatform = state.platform || "website";

    if (trimmed.startsWith("@")) {
      const handle = trimmed.slice(1).split(/[/?#]/)[0];
      if (state.platform === "telegram") {
        urlForParse = "https://t.me/" + handle;
        detectedPlatform = "telegram";
      } else {
        urlForParse = "https://www.instagram.com/" + handle;
        detectedPlatform = "instagram";
      }
    } else if (!/^https?:\/\//i.test(trimmed)) {
      urlForParse = "https://" + trimmed;
    }

    let hostname = "";
    let pathname = "/";
    let search = "";
    let isHttps = !isExplicitHttp;
    try {
      const parsed = new URL(urlForParse);
      hostname = parsed.hostname.toLowerCase();
      pathname = parsed.pathname || "/";
      search = parsed.search || "";
      isHttps = parsed.protocol === "https:";
    } catch (_) {
      hostname = trimmed.replace(/^https?:\/\//i, "").split("/")[0].toLowerCase();
    }

    const cleanHost = hostname.replace(/^www\./, "");
    if (cleanHost.includes("instagram.com")) detectedPlatform = "instagram";
    else if (cleanHost === "t.me" || cleanHost.includes("telegram.me")) detectedPlatform = "telegram";
    else if (cleanHost.includes("wildberries")) detectedPlatform = "wildberries";
    else if (cleanHost.includes("ozon")) detectedPlatform = "ozon";
    else if (cleanHost.includes("aliexpress")) detectedPlatform = "aliexpress";
    else if (cleanHost.includes("lalafo") || cleanHost.includes("avito")) detectedPlatform = "lalafo";
    else if (!trimmed.startsWith("@")) detectedPlatform = "website";

    const parts = cleanHost.split(".").filter(Boolean);
    const registrableDomain = parts.length >= 2 ? parts.slice(-2).join(".") : cleanHost;

    return {
      normalizedUrl: urlForParse,
      hostname: cleanHost,
      registrableDomain,
      platform: detectedPlatform,
      pathname,
      search,
      isHttps,
      subdomainDepth: parts.length,
    };
  }

  function lookupCountryCodeByIp(ip) {
    if (!ip) return "UN";
    const seg = ip.split(".").map((n) => parseInt(n, 10));
    if (seg.length !== 4 || seg.some(isNaN)) return "UN";
    const [a, b] = seg;
    if (a === 127 || a === 10 || (a === 192 && b === 168) || (a === 172 && b >= 16 && b <= 31)) return "LOCAL";
    if (a === 194 && b === 152) return "KG";
    if (a === 91 && b === 198) return "NL";
    if (a === 185 && b === 220) return "DE";
    if (a === 45 && b === 134) return "RU";
    if (a === 195 && (b === 138 || b === 210)) return "RU";
    if (a === 77 || a === 85 || a === 95) return "RU";
    if (a === 185 || a === 212) return "EU";
    if (a === 140 || a === 104 || a === 172 || a === 34 || a === 35 || a === 52 || a === 54 || a === 13) return "US";
    return "GLOBAL";
  }

  async function fetchJsonWithTimeout(url, timeoutMs) {
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), timeoutMs);
    try {
      const resp = await fetch(url, { signal: ctrl.signal });
      clearTimeout(timer);
      if (!resp.ok) return { ok: false, status: resp.status, data: null };
      const data = await resp.json();
      return { ok: true, status: resp.status, data };
    } catch (_) {
      clearTimeout(timer);
      return { ok: false, status: 0, data: null };
    }
  }

  async function inspectUrlLiveInBrowser(rawUrl) {
    const info = normalizeAndClassifyUrl(rawUrl);
    const domain = info.registrableDomain;
    const isRawIp = /^\d{1,3}(\.\d{1,3}){3}$/.test(info.hostname);

    const dnsUrl = `https://dns.google/resolve?name=${encodeURIComponent(info.hostname)}&type=A`;
    const rdapUrl = `https://rdap.org/domain/${encodeURIComponent(domain)}`;

    const [dnsSettled, rdapSettled] = await Promise.allSettled([
      isRawIp ? Promise.resolve({ ok: true, status: 200, data: { Status: 0, Answer: [{ type: 1, data: info.hostname }] } }) : fetchJsonWithTimeout(dnsUrl, 3000),
      isRawIp ? Promise.resolve({ ok: false, status: 0, data: null }) : fetchJsonWithTimeout(rdapUrl, 3000),
    ]);

    let serverIp = null;
    let serverCountry = null;
    let fetchStatus = "OK";

    if (dnsSettled.status === "fulfilled" && dnsSettled.value.ok && dnsSettled.value.data) {
      const dns = dnsSettled.value.data;
      if (dns.Status === 3) {
        fetchStatus = "UNREACHABLE";
      } else if (Array.isArray(dns.Answer)) {
        const aRec = dns.Answer.find((a) => a.type === 1 && a.data);
        if (aRec) {
          serverIp = aRec.data;
          serverCountry = lookupCountryCodeByIp(serverIp);
        }
      }
    } else if (!isRawIp) {
      fetchStatus = "RESTRICTED_BY_SITE";
    }

    let domainAgeDays = null;
    let rdapRegistrar = null;
    if (rdapSettled.status === "fulfilled" && rdapSettled.value.ok && rdapSettled.value.data) {
      const rdap = rdapSettled.value.data;
      if (Array.isArray(rdap.events)) {
        const regEvent = rdap.events.find((ev) => ev.eventAction === "registration" && ev.eventDate);
        if (regEvent) {
          const regMs = Date.parse(regEvent.eventDate);
          if (!isNaN(regMs)) {
            domainAgeDays = Math.max(0, Math.floor((Date.now() - regMs) / 86400000));
          }
        }
      }
      if (Array.isArray(rdap.entities)) {
        const regEnt = rdap.entities.find((e) => Array.isArray(e.roles) && e.roles.includes("registrar"));
        if (regEnt && regEnt.vcardArray && Array.isArray(regEnt.vcardArray[1])) {
          const fn = regEnt.vcardArray[1].find((item) => item[0] === "fn");
          if (fn && fn[3]) rdapRegistrar = String(fn[3]);
        }
      }
    }

    const tld = info.hostname.includes(".") ? info.hostname.split(".").pop() : "";
    const isPunycode = info.hostname.includes("xn--");
    const isRiskyTld = RISKY_TLDS.includes(tld);
    const typosquat =
      info.hostname.includes("w1ldberries") ||
      info.hostname.includes("oz0n") ||
      info.hostname.includes("kaspi-pay") ||
      info.hostname.includes("app1e") ||
      (info.hostname.includes("apple") && !info.hostname.endsWith("apple.com")) ||
      (info.hostname.includes("wildberries") && !info.hostname.endsWith("wildberries.ru") && !info.hostname.endsWith("wildberries.kz"));

    const fullStr = (info.hostname + info.pathname + info.search).toLowerCase();
    const matchedKeywords = SUSPICIOUS_KW.filter((kw) => fullStr.includes(kw));
    const isTrustedBrand = TRUSTED_BRANDS.some((b) => info.hostname === b || info.hostname.endsWith("." + b));

    return {
      normalized_url: info.normalizedUrl,
      registrable_domain: domain,
      hostname: info.hostname,
      platform: info.platform,
      fetch_status: fetchStatus,
      is_https: info.isHttps,
      is_raw_ip: isRawIp,
      is_punycode: isPunycode,
      tld,
      is_risky_tld: isRiskyTld,
      typosquat,
      subdomain_depth: info.subdomainDepth,
      matched_keywords: matchedKeywords,
      is_trusted_brand: isTrustedBrand,
      server_ip: serverIp,
      server_country: serverCountry,
      domain_age_days: domainAgeDays,
      rdap_registrar: rdapRegistrar,
    };
  }

  function scoreDualUrlInBrowser(inspected, overrides, complaints) {
    const start = performance.now();
    const buyerRisks = [];
    const sellerRisks = [];
    let buyerScore = 0;
    let sellerScore = 0;

    function addBuyer(source, impact, titleRu, titleEn, descRu, descEn) {
      buyerScore += impact;
      buyerRisks.push({ source, impact, titleRu, titleEn, descRu, descEn });
    }

    function addSeller(source, impact, titleRu, titleEn, descRu, descEn) {
      sellerScore += impact;
      sellerRisks.push({ source, impact, titleRu, titleEn, descRu, descEn });
    }

    if (inspected.fetch_status === "UNREACHABLE") {
      addBuyer("RULE", 30, "Домен не резолвится в DNS (NXDOMAIN)", "Domain Unreachable (NXDOMAIN)", "Сервер не найден в публичном DNS — высокий риск фишинга или закрытой однодневки.", "Hostname failed DNS A-record resolution.");
      addSeller("RULE", 20, "Нерабочий или удалённый домен контрагента", "Unreachable Storefront Endpoint", "Невозможно проверить вебхуки и возвраты на этом домене.", "Storefront host cannot be verified.");
    }
    if (!inspected.is_https) {
      addBuyer("RULE", 20, "Незащищённое соединение HTTP", "Unencrypted HTTP Checkout", "Отсутствует TLS/HTTPS шифрование платёжной формы.", "Checkout lacks HTTPS encryption.");
      addSeller("RULE", 18, "Отсутствие HTTPS повышает риск перехвата токенов", "Missing TLS Exposes Session Tokens", "Незащищённый трафик приводит к компрометации сессий.", "Unencrypted traffic risks credential interception.");
    }
    if (inspected.is_raw_ip) {
      addBuyer("RULE", 30, "Магазин открыт на прямом IP-адресе", "Direct Raw IP Host", "Официальные витрины не принимают оплату на голом IP без домена.", "Legitimate merchants do not operate checkout on a raw IP.");
      addSeller("RULE", 22, "Анонимная инфраструктура без домена", "Anonymous IP-Only Infrastructure", "Высокая вероятность одноразового дроп-шлюза.", "High probability of ephemeral mule endpoint.");
    }
    if (inspected.is_punycode) {
      addBuyer("RULE", 28, "Punycode-домен (xn-- подмена символов)", "Punycode Homograph (xn--)", "Кодировка xn-- часто маскирует фейковый домен под известный бренд.", "IDN punycode is commonly used for lookalike phishing.");
    }
    if (inspected.typosquat) {
      addBuyer("RULE", 35, "Имитация известного бренда в домене", "Brand Lookalike / Typosquatting", `Домен ${inspected.hostname} мимикрирует под крупный бренд.`, `Hostname ${inspected.hostname} imitates an established brand.`);
      addSeller("RULE", 25, "Высокий риск чарджбэков из-за фишинга", "Brand-Impersonation Chargeback Risk", "Фишинговые витрины генерируют 100% оспариваний.", "Impersonation domains drive total chargeback loss.");
    }
    if (inspected.is_risky_tld) {
      addBuyer("RULE", 16, `Дешёвая рисковая доменная зона (.${inspected.tld})`, `High-Risk TLD (.${inspected.tld})`, "Доменные зоны .xyz/.top/.shop массово используются мошенниками.", "Disposable TLDs are frequently abused by scam storefronts.");
    }
    if (inspected.subdomain_depth >= 4 && !inspected.is_trusted_brand) {
      addBuyer("RULE", 10, "Глубокий поддомен (сложная структура URL)", "Deep Subdomain Structure", `Хост ${inspected.hostname} содержит ${inspected.subdomain_depth} уровней.`, `Hostname ${inspected.hostname} has ${inspected.subdomain_depth} levels.`);
    }
    if (inspected.matched_keywords.length > 0 && !inspected.is_trusted_brand) {
      const imp = Math.min(20, inspected.matched_keywords.length * 8);
      addBuyer("RULE", imp, `Триггерные слова в URL (${inspected.matched_keywords.slice(0, 3).join(", ")})`, `Suspicious URL Keywords (${inspected.matched_keywords.slice(0, 3).join(", ")})`, "Ключевые слова акций и быстрой оплаты характерны для фишинга.", "Promotional or forced-pay URL tokens detected.");
    }

    const effectiveAge = overrides && overrides.age !== null ? overrides.age : inspected.domain_age_days;
    if (effectiveAge !== null && effectiveAge <= 30) {
      const imp = effectiveAge <= 7 ? 28 : 20;
      addBuyer("RULE", imp, `Свежая регистрация домена (${effectiveAge} дн.)`, `Fresh Domain Age (${effectiveAge}d)`, "По данным RDAP домен зарегистрирован менее 30 дней назад.", "RDAP registration is under 30 days old.");
      addSeller("RULE", 18, "Недостаточная история домена для высокого лимита", "Thin Merchant Tenure (<30d)", "Новые витрины требуют удержания выплат (rolling reserve).", "Fresh domains warrant payout reserve.");
    } else if (effectiveAge !== null && effectiveAge > 365) {
      addSeller("ML", 6, "Низкий риск закрытия: домен старше 1 года", "Low Exit-Scam Risk (>1y RDAP)", `Домен существует ${effectiveAge} дн. по данным RDAP.`, `RDAP shows ${effectiveAge}d operational history.`);
    }

    if (inspected.server_country && !["KG", "RU", "KZ", "LOCAL", "US"].includes(inspected.server_country)) {
      addSeller("RULE", 14, `Сервер в удалённой юрисдикции (${inspected.server_country})`, `Cross-Border Server Geo (${inspected.server_country})`, "Удалённый хостинг повышает риск расхождения ГЕО при оплате.", "Remote server jurisdiction adds cross-border friction.");
    }

    if (complaints >= 1) {
      const imp = 20 + Math.min(25, complaints * 8);
      addBuyer("RULE", imp, `Жалобы покупателей в базе (${complaints})`, `Community Scam Reports (${complaints})`, "Другие пользователи уже сообщали об обмане по этому адресу.", "Buyers reported scam activity for this seller.");
      addSeller("RULE", 24, "Повышенный уровень споров по профилю", "Elevated Dispute Rate", "Жалобы указывают на риск массовых возвратов.", "Reports correlate with elevated dispute volume.");
    }

    if (overrides) {
      const discount = overrides.marketPrice > 0 ? Math.max(0, ((overrides.marketPrice - overrides.sellerPrice) / overrides.marketPrice) * 100) : 0;
      if (discount >= 40) {
        const imp = discount >= 60 ? 34 : 22;
        addBuyer("RULE", imp, `Аномальная скидка (-${discount.toFixed(0)}%)`, `Price Anomaly (-${discount.toFixed(0)}%)`, "Цена существенно ниже рыночной.", "Quote is steeply below market.");
      }
      if (overrides.prepay && overrides.noPickup) {
        addBuyer("RULE", 25, "100% предоплата + отказ от самовывоза", "Full Prepayment + No Pickup", "Оплата наперёд без возможности осмотреть товар.", "Upfront payment without inspection.");
      }
      if (overrides.personalCard) {
        addBuyer("RULE", 20, "Перевод на личную карту (P2P)", "Personal Card P2P Transfer", "Нет банковского чарджбэка при P2P-переводе.", "P2P transfers forfeit chargeback rights.");
        addSeller("RULE", 22, "Обход официального эквайринга (P2P)", "Off-Gateway P2P Settlement", "Отсутствие 3-D Secure повышает риск блокировки.", "Off-gateway settlement bypasses 3-DS.");
      }
      if (overrides.email && isDisposableEmail(overrides.email)) {
        addBuyer("RULE", 18, "Одноразовый email продавца", "Disposable Seller Email", "Используется сервис временной почты.", "Contact uses disposable inbox.");
      }
    }

    // Platform-specific seller risk (chargeback/carding exposure)
    if (inspected.platform === "instagram" || inspected.platform === "telegram") {
      addSeller("ML", 16, "Социальная коммерция: риск friendly fraud и споров", "Social Commerce Dispute Exposure", "Сделки через мессенджеры чаще оспариваются без фискального чека.", "Social-channel orders lack standardized invoice proofs.");
    } else if (inspected.is_trusted_brand) {
      addSeller("ML", 8, "Верифицированная площадка с эскроу-защитой", "Verified Marketplace Escrow", "Стандартизированный 3-DS чекаут снижает риск фрода.", "Standardized 3-DS checkout lowers fraud risk.");
    } else {
      addSeller("ML", 12, "Стандартный риск возвратов и кардинга на сайте", "Baseline Card-Not-Present Risk", "Рекомендуется проверка BIN и ГЕО покупателя при оплате.", "Recommend BIN & IP geo screening at checkout.");
    }

    const isClosedSocial = ["instagram", "tiktok", "whatsapp"].includes(inspected.platform);
    const isLimited = isClosedSocial || ["LIMITED_BY_PLATFORM", "RESTRICTED_BY_SITE"].includes(inspected.fetch_status);
    if (isClosedSocial) {
      inspected.domain_age_days = null;
      inspected.rdap_registrar = null;
      inspected.fetch_status = "LIMITED_BY_PLATFORM";
      addBuyer("RULE", 18, "Площадка скрыла профиль продавца", "Platform Restricted Profile", "Соцсеть блокирует автопроверку; добавьте скриншот или текст переписки для проверки.", "Platform blocks automated scraping; attach a screenshot or chat text.");
    }

    buyerScore = Math.min(100, buyerScore);
    sellerScore = Math.min(100, sellerScore);

    const mlScore = Math.min(100, Math.max(4, buyerScore * 0.65 + (inspected.is_trusted_brand ? 5 : 18)));
    const ruleScore = buyerScore;
    let combinedRisk = Math.min(100, Math.max(0, buyerScore * 0.72 + sellerScore * 0.28));
    if (complaints >= 2 || buyerScore >= 70) combinedRisk = Math.max(combinedRisk, 70);
    if (isLimited) combinedRisk = Math.max(combinedRisk, 42);
    if (inspected.is_trusted_brand && !isLimited && !overrides && complaints === 0 && inspected.is_https) {
      combinedRisk = Math.min(combinedRisk, 16);
    }

    const trustScore = Math.round(Math.min(100, Math.max(0, 100 - combinedRisk)));
    const verdict = trustScore >= 70 ? "SAFE" : trustScore >= 40 ? "CAUTION" : "SCAM";

    buyerRisks.sort((a, b) => b.impact - a.impact);
    sellerRisks.sort((a, b) => b.impact - a.impact);
    const allReasons = [...buyerRisks, ...sellerRisks].sort((a, b) => b.impact - a.impact);

    return {
      id: "chk_" + Date.now(),
      targetInput: inspected.normalized_url,
      normalized: inspected.hostname,
      platform: inspected.platform,
      source: "OFFLINE_FALLBACK",
      inspected: {
        ...inspected,
        data_confidence: isLimited ? "LIMITED_BY_PLATFORM" : "LOW",
        ai_analysis_used: false,
        ai_red_flags: [],
      },
      complaints,
      mlScore,
      ruleScore,
      buyerRiskScore: buyerScore,
      sellerRiskScore: sellerScore,
      riskScore: combinedRisk,
      trustScore,
      verdict,
      buyerRisks,
      sellerRisks,
      reasons: allReasons,
      recommendationsRu: [],
      recommendationsEn: [],
      latencyMs: Math.max(0.1, performance.now() - start),
      createdAt: new Date().toISOString().slice(0, 19).replace("T", " "),
    };
  }

  // Wake free-tier Render container in background as soon as the site opens
  if (typeof fetch === "function") {
    fetch(`${RENDER_API_BASE}/health`, { mode: "cors" }).catch(() => {});
  }

  function compressImageToBase64(file, maxDim, quality) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onerror = () => reject(new Error("File read error"));
      reader.onload = () => {
        const img = new Image();
        img.onerror = () => reject(new Error("Invalid image"));
        img.onload = () => {
          let w = img.width;
          let h = img.height;
          if (w > maxDim || h > maxDim) {
            if (w >= h) {
              h = Math.round((h * maxDim) / w);
              w = maxDim;
            } else {
              w = Math.round((w * maxDim) / h);
              h = maxDim;
            }
          }
          const canvas = document.createElement("canvas");
          canvas.width = w;
          canvas.height = h;
          const ctx = canvas.getContext("2d");
          ctx.drawImage(img, 0, 0, w, h);
          const dataUrl = canvas.toDataURL("image/jpeg", quality || 0.78);
          const idx = dataUrl.indexOf(";base64,");
          resolve({
            base64: idx >= 0 ? dataUrl.slice(idx + 8) : dataUrl,
            mime: "image/jpeg",
            name: file.name,
          });
        };
        img.src = reader.result;
      };
      reader.readAsDataURL(file);
    });
  }

  async function tryBackendPublicInspect(rawTarget, overrides, evidence) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 35000);
    try {
      const payload = { target_input: rawTarget };
      if (overrides) {
        if (overrides.sellerPrice > 0) payload.seller_price = overrides.sellerPrice;
        if (overrides.marketPrice > 0) payload.market_price = overrides.marketPrice;
        if (overrides.age !== null && overrides.age !== undefined) payload.account_age_days = overrides.age;
        if (overrides.email) payload.contact_email = overrides.email;
        payload.requires_full_prepayment = Boolean(overrides.prepay);
        payload.refuses_pickup = Boolean(overrides.noPickup);
        payload.uses_personal_card_transfer = Boolean(overrides.personalCard);
        payload.stock_photos_suspected = Boolean(overrides.stockPhotos);
      }
      if (evidence) {
        if (evidence.text && evidence.text.trim()) payload.evidence_text = evidence.text.trim();
        if (evidence.screenshot && evidence.screenshot.base64) {
          payload.screenshot_base64 = evidence.screenshot.base64;
          payload.screenshot_mime = evidence.screenshot.mime || "image/jpeg";
        }
      }
      const res = await fetch(`${getApiBase()}/public/inspect`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
        signal: controller.signal,
      });
      if (!res.ok) return null;
      const rec = await res.json();
      const s = rec.extracted_summary || {};
      return {
        id: rec.id || ("chk_" + Date.now()),
        targetInput: rec.target_input || rawTarget,
        normalized: rec.normalized_seller || s.registrable_domain || rawTarget,
        platform: rec.platform || s.platform || "website",
        source: "LIVE_RUST_API",
        inspected: {
          normalized_url: s.normalized_url || rawTarget,
          registrable_domain: s.registrable_domain || "",
          hostname: s.seller_name || s.registrable_domain || rawTarget,
          platform: s.platform || rec.platform || "website",
          fetch_status: s.fetch_status || "OK",
          is_https: Boolean(s.is_https),
          tld: (s.registrable_domain || "").split(".").pop() || "",
          server_ip: s.server_ip || null,
          server_country: s.server_country || null,
          domain_age_days: s.domain_age_days !== undefined ? s.domain_age_days : null,
          rdap_registrar: s.rdap_registrar || null,
          seller_name: s.seller_name || null,
          seller_id: s.seller_id || null,
          seller_legal_id: s.seller_legal_id || null,
          detected_price: s.detected_price !== undefined ? s.detected_price : null,
          detected_currency: s.detected_currency || null,
          detected_followers: s.detected_followers !== undefined ? s.detected_followers : null,
          detected_reviews: s.detected_reviews !== undefined ? s.detected_reviews : null,
          data_confidence: s.data_confidence || "MEDIUM",
          threat_feed_match: Boolean(s.threat_feed_match),
          platform_verified: Boolean(s.platform_verified),
          platform_scam_flag: Boolean(s.platform_scam_flag),
          ai_analysis_used: Boolean(s.ai_analysis_used),
          ai_risk_score: s.ai_risk_score !== undefined ? s.ai_risk_score : null,
          ai_summary_ru: s.ai_summary_ru || null,
          ai_summary_en: s.ai_summary_en || null,
          ai_red_flags: s.ai_red_flags || [],
          review_snippets: s.review_snippets || [],
          reviews_negative_hits: s.reviews_negative_hits || 0,
          reviews_fake_burst_suspected: Boolean(s.reviews_fake_burst_suspected),
          reviews_summary_ru: s.reviews_summary_ru || null,
          reviews_summary_en: s.reviews_summary_en || null,
        },
        complaints: rec.community_complaints || 0,
        mlScore: rec.ml_score || 0,
        ruleScore: rec.rule_score || 0,
        buyerRiskScore: rec.buyer_risk_score || 0,
        sellerRiskScore: rec.seller_risk_score || 0,
        riskScore: rec.risk_score || 0,
        trustScore: rec.trust_score !== undefined ? rec.trust_score : 50,
        verdict: rec.verdict || "CAUTION",
        buyerRisks: (rec.buyer_risks || []).map((r) => ({
          source: r.source, impact: r.impact,
          titleRu: r.title_ru, titleEn: r.title_en,
          descRu: r.description_ru, descEn: r.description_en,
        })),
        sellerRisks: (rec.seller_risks || []).map((r) => ({
          source: r.source, impact: r.impact,
          titleRu: r.title_ru, titleEn: r.title_en,
          descRu: r.description_ru, descEn: r.description_en,
        })),
        reasons: (rec.reasons || []).map((r) => ({
          source: r.source, impact: r.impact,
          titleRu: r.title_ru, titleEn: r.title_en,
          descRu: r.description_ru, descEn: r.description_en,
        })),
        recommendationsRu: rec.recommendations_ru || [],
        recommendationsEn: rec.recommendations_en || [],
        latencyMs: rec.latency_ms || 1.0,
        createdAt: (rec.created_at || new Date().toISOString()).slice(0, 19).replace("T", " "),
      };
    } catch (_) {
      return null;
    } finally {
      clearTimeout(timer);
    }
  }

  async function runLiveBuyerCheck(saveToHistory, customTarget, customEvidence) {
    const targetInput = document.getElementById("bc-target");
    const rawTarget = (customTarget || targetInput.value).trim();
    if (!rawTarget) {
      targetInput.focus();
      return null;
    }
    const btn = document.getElementById("bc-submit-btn");
    const recheckBtn = document.getElementById("br-recheck-evidence-btn");
    const lang = state.lang;
    btn.disabled = true;
    if (recheckBtn) recheckBtn.disabled = true;
    btn.textContent = lang === "ru" ? "Пробуждаем Rust API..." : "Inspecting Rust API...";

    let overrides = null;
    if (state.manualDetailsEdited) {
      const sp = parseFloat(document.getElementById("bc-seller-price").value);
      const mp = parseFloat(document.getElementById("bc-market-price").value);
      const ageVal = parseInt(document.getElementById("bc-age").value, 10);
      overrides = {
        sellerPrice: isNaN(sp) ? 100 : sp,
        marketPrice: isNaN(mp) ? 100 : mp,
        age: isNaN(ageVal) ? null : ageVal,
        email: document.getElementById("bc-email").value.trim(),
        prepay: Boolean(document.getElementById("bc-prepay").checked),
        noPickup: Boolean(document.getElementById("bc-no-pickup").checked),
        personalCard: Boolean(document.getElementById("bc-personal-card").checked),
        stockPhotos: Boolean(document.getElementById("bc-stock-photos").checked),
      };
    }

    const homeText = (document.getElementById("bc-evidence-text")?.value || "").trim();
    const evidence = customEvidence || {
      text: homeText,
      screenshot: state.pendingScreenshot,
    };

    let report = await tryBackendPublicInspect(rawTarget, overrides, evidence);
    if (!report) {
      const inspected = await inspectUrlLiveInBrowser(rawTarget);
      const complaints = Number(state.complaints[inspected.hostname] || 0);
      report = scoreDualUrlInBrowser(inspected, overrides, complaints);
    }

    btn.disabled = false;
    if (recheckBtn) recheckBtn.disabled = false;
    btn.textContent = UI_TEXT[state.lang].bhCheckBtn;

    state.currentReport = report;
    if (saveToHistory) {
      state.history = [report, ...state.history.filter((h) => h.id !== report.id)].slice(0, 20);
      saveJson(HISTORY_KEY, state.history);
      renderBuyerHistory();
    }
    renderBuyerReport();
    return report;
  }

  /* ================= RENDER BUYER REPORT & FACTS ================= */
  function renderRiskCardList(containerId, list, emptyRu, emptyEn) {
    const box = document.getElementById(containerId);
    clearNode(box);
    const lang = state.lang;
    if (!list || list.length === 0) {
      box.appendChild(el("div", "empty-box", lang === "ru" ? emptyRu : emptyEn));
      return;
    }
    for (const r of list) {
      const card = el("div", "factor-item");
      const head = el("div", "factor-head");
      const left = el("div", "factor-left");
      left.appendChild(el("span", r.source === "ML" ? "source-tag source-tag-ml" : "source-tag", r.source));
      left.appendChild(el("span", "factor-title", lang === "ru" ? r.titleRu : r.titleEn));
      head.appendChild(left);
      head.appendChild(el("span", "factor-impact mono", `+${r.impact}`));
      card.appendChild(head);
      card.appendChild(el("p", "factor-desc", lang === "ru" ? r.descRu : r.descEn));
      box.appendChild(card);
    }
  }

  function renderBuyerReport() {
    const rep = state.currentReport;
    const lang = state.lang;
    if (!rep) {
      document.getElementById("br-target-sub").textContent = lang === "ru" ? "Введите ссылку на главной вкладке для проверки." : "Enter a URL on the Home tab to inspect.";
      clearNode(document.getElementById("br-site-facts-grid"));
      renderRiskCardList("br-buyer-risks-list", [], "Проверка ещё не запускалась.", "No inspection run yet.");
      renderRiskCardList("br-seller-risks-list", [], "Проверка ещё не запускалась.", "No inspection run yet.");
      renderRiskCardList("br-factors-list", [], "Проверка ещё не запускалась.", "No inspection run yet.");
      return;
    }
    const ins = rep.inspected;

    document.getElementById("br-target-sub").textContent = `${rep.targetInput} (${rep.normalized})`;
    document.getElementById("br-trust-score").textContent = String(rep.trustScore);
    document.getElementById("br-platform-pill").textContent = rep.platform;
    document.getElementById("br-fetch-pill").textContent = ins.fetch_status;
    document.getElementById("br-latency-pill").textContent = `${rep.latencyMs.toFixed(1)} ms`;
    document.getElementById("br-buyer-risk-val").textContent = rep.buyerRiskScore.toFixed(1);
    document.getElementById("br-seller-risk-val").textContent = rep.sellerRiskScore.toFixed(1);
    document.getElementById("br-complaints-val").textContent = String(rep.complaints);

    const srcPill = document.getElementById("br-source-pill");
    const isLive = rep.source === "LIVE_RUST_API";
    srcPill.textContent = isLive ? "Live Rust API" : "Offline Fallback";
    srcPill.className = isLive ? "mini-tag mini-tag-safe mono" : "mini-tag mini-tag-warn mono";

    const confPill = document.getElementById("br-confidence-pill");
    const conf = ins.data_confidence || "MEDIUM";
    confPill.textContent =
      conf === "HIGH"
        ? (lang === "ru" ? "Полные данные" : "High Confidence")
        : conf === "LIMITED_BY_PLATFORM"
        ? (lang === "ru" ? "Скрыто площадкой" : "Limited by Platform")
        : (lang === "ru" ? "Базовые данные" : "Medium Confidence");
    confPill.className =
      conf === "HIGH" ? "mini-tag mini-tag-safe mono" : conf === "LIMITED_BY_PLATFORM" ? "mini-tag mini-tag-warn mono" : "mini-tag mono";

    const limitedBanner = document.getElementById("br-limited-banner");
    limitedBanner.classList.toggle("is-hidden", conf !== "LIMITED_BY_PLATFORM");

    const aiCard = document.getElementById("br-ai-card");
    if (ins.ai_analysis_used) {
      aiCard.classList.remove("is-hidden");
      const aiScore = ins.ai_risk_score !== null && ins.ai_risk_score !== undefined ? ins.ai_risk_score : 0;
      document.getElementById("br-ai-score-pill").textContent = `${aiScore.toFixed(0)} / 100`;
      document.getElementById("br-ai-summary").textContent = lang === "ru" ? (ins.ai_summary_ru || "") : (ins.ai_summary_en || "");
      const flagsEl = document.getElementById("br-ai-flags");
      clearNode(flagsEl);
      for (const f of ins.ai_red_flags || []) {
        flagsEl.appendChild(el("li", "", f));
      }
    } else {
      aiCard.classList.add("is-hidden");
    }

    const revCard = document.getElementById("br-reviews-card");
    const revSummary = lang === "ru" ? ins.reviews_summary_ru : ins.reviews_summary_en;
    if (revSummary || (ins.review_snippets && ins.review_snippets.length > 0)) {
      revCard.classList.remove("is-hidden");
      const revBadge = document.getElementById("br-reviews-badge");
      if (ins.reviews_negative_hits > 0 || ins.reviews_fake_burst_suspected) {
        revBadge.textContent = lang === "ru" ? `Риски: ${ins.reviews_negative_hits}` : `Flags: ${ins.reviews_negative_hits}`;
        revBadge.className = "mini-tag mini-tag-danger mono";
      } else {
        revBadge.textContent = lang === "ru" ? "Чисто" : "Clean";
        revBadge.className = "mini-tag mini-tag-safe mono";
      }
      document.getElementById("br-reviews-summary").textContent = revSummary || "";
      const revList = document.getElementById("br-reviews-snippets");
      clearNode(revList);
      for (const sn of ins.review_snippets || []) {
        revList.appendChild(el("li", "", sn));
      }
    } else {
      revCard.classList.add("is-hidden");
    }

    document.getElementById("br-buyer-score-pill").textContent = `${rep.buyerRiskScore.toFixed(1)} / 100`;
    document.getElementById("br-seller-score-pill").textContent = `${rep.sellerRiskScore.toFixed(1)} / 100`;

    const httpsPill = document.getElementById("br-https-pill");
    httpsPill.textContent = ins.is_https ? "HTTPS / TLS" : "HTTP (Unencrypted)";
    httpsPill.className = ins.is_https ? "mini-tag mini-tag-safe mono" : "mini-tag mini-tag-danger mono";

    const badge = document.getElementById("br-verdict-badge");
    badge.textContent = rep.verdict;
    badge.className = "badge " + (rep.verdict === "SCAM" ? "badge-block" : rep.verdict === "CAUTION" ? "badge-review" : "badge-approve");

    const bar = document.getElementById("br-trust-bar");
    bar.style.width = `${rep.trustScore}%`;
    bar.className = "progress-fill " + (rep.verdict === "SCAM" ? "fill-block" : rep.verdict === "CAUTION" ? "fill-review" : "fill-approve");

    // Render Extracted Site Facts Grid
    const factsGrid = document.getElementById("br-site-facts-grid");
    clearNode(factsGrid);
    const sellerVal = ins.seller_name
      ? (ins.seller_legal_id ? `${ins.seller_name} (${ins.seller_legal_id})` : ins.seller_name)
      : (ins.registrable_domain || "—");
    const priceFollowersVal = ins.detected_price
      ? `${ins.detected_price} ${ins.detected_currency || ""}`
      : ins.detected_followers !== null && ins.detected_followers !== undefined
      ? `${ins.detected_followers.toLocaleString("ru-RU")} ${lang === "ru" ? "подп." : "subs"}`
      : "—";
    const threatVal = ins.threat_feed_match
      ? (lang === "ru" ? "НАЙДЕН В OPENPHISH!" : "OPENPHISH MATCH!")
      : (ins.platform_scam_flag ? "SCAM FLAG" : (lang === "ru" ? "Чисто" : "Clean"));

    const facts = [
      [lang === "ru" ? "Продавец / Юрлицо" : "Seller / Legal ID", sellerVal],
      [lang === "ru" ? "Возраст (RDAP / посты)" : "Tenure (RDAP / Posts)", ins.domain_age_days !== null && ins.domain_age_days !== undefined ? `${ins.domain_age_days} ${lang === "ru" ? "дн." : "d"}` : (lang === "ru" ? "Скрыто / н/д" : "Hidden / N/A")],
      [lang === "ru" ? "Сервер и ГЕО (DNS)" : "Server & Geo (DNS)", ins.server_ip ? `${ins.server_ip} (${ins.server_country})` : "—"],
      [lang === "ru" ? "Цена / Аудитория" : "Price / Audience", priceFollowersVal],
      [lang === "ru" ? "База фишинга" : "Threat Intel", threatVal],
      [lang === "ru" ? "Домен / Платформа" : "Domain / Platform", `${ins.registrable_domain || "—"} · ${ins.platform}`],
    ];
    for (const [k, v] of facts) {
      const cell = el("div", "fact-cell");
      cell.appendChild(el("div", "fact-label", k));
      cell.appendChild(el("div", "fact-val mono", v));
      factsGrid.appendChild(cell);
    }

    // Render Dual Risk Columns
    renderRiskCardList("br-buyer-risks-list", rep.buyerRisks, "Риски для покупателя не выявлены.", "No buyer risks detected.");
    renderRiskCardList("br-seller-risks-list", rep.sellerRisks, "Риски для продавца не выявлены.", "No seller risks detected.");
    renderRiskCardList("br-factors-list", rep.reasons, "Факторов риска не обнаружено.", "No risk factors detected.");

    const ov = document.getElementById("br-overview-summary");
    clearNode(ov);
    ov.appendChild(
      el(
        "p",
        "card-subtitle",
        lang === "ru"
          ? `Домен: ${ins.hostname}, IP: ${ins.server_ip || "н/д"} (${ins.server_country || "—"}), возраст RDAP: ${ins.domain_age_days !== null ? ins.domain_age_days + " дн." : "н/д"}, жалоб: ${rep.complaints}.`
          : `Host: ${ins.hostname}, IP: ${ins.server_ip || "N/A"} (${ins.server_country || "—"}), RDAP age: ${ins.domain_age_days !== null ? ins.domain_age_days + "d" : "N/A"}, reports: ${rep.complaints}.`
      )
    );

    const recsEl = document.getElementById("br-recs-list");
    clearNode(recsEl);
    const backendRecs = lang === "ru" ? rep.recommendationsRu : rep.recommendationsEn;
    const recs =
      backendRecs && backendRecs.length > 0
        ? backendRecs
        : rep.verdict === "SCAM"
        ? lang === "ru"
          ? ["Не переводите деньги на личную карту (P2P).", "Не вводите данные карты на этом домене."]
          : ["Do not send P2P card transfers.", "Do not enter card details on this domain."]
        : lang === "ru"
        ? ["Проверьте юридические реквизиты и отзывы.", "Оплачивайте через официальный шлюз с 3-D Secure."]
        : ["Verify legal entity and independent reviews.", "Pay via official 3-D Secure checkout."];
    for (const r of recs) recsEl.appendChild(el("li", "", r));
  }

  /* ================= TEXTS & REST OF UI ================= */
  const UI_TEXT = {
    ru: {
      pageTitle: "VeriFlow — Платформа проверки сделок и антифрода",
      gwBrandSub: "Двухконтурная защита сделок",
      gwPill: "Двойная защита сделок",
      gwTitle: "Выберите режим работы в VeriFlow",
      gwSubtitle: "Проверка магазинов и соцсетей для покупателей + панель контроля заказов и рисков для бизнеса.",
      gwBuyerKicker: "ДЛЯ ПОКУПАТЕЛЕЙ",
      gwBuyerTitle: "Я Покупатель",
      gwBuyerDesc: "Проверяйте любой сайт или профиль продавца по реальному DNS, RDAP возрасту домена и рискам сделки до оплаты.",
      gwBuyerBtn: "Войти как Покупатель →",
      gwSellerKicker: "ДЛЯ БИЗНЕСА И КОМАНД",
      gwSellerTitle: "Я Продавец / Бизнес",
      gwSellerDesc: "Мониторинг заказов в реальном времени, ручная проверка подозрительных платежей, правила защиты, интеграции и IP Guard.",
      gwSellerBtn: "Войти как Продавец →",
      switchRoleBtn: "Сменить роль",

      bhPill: "Для покупателей",
      bhTitleLine1: "Проверь магазин",
      bhTitlePre: "перед ",
      bhTitleAccent: "покупкой",
      bhSubtitle: "Вставьте любую ссылку, домен или @профиль — выполним живую проверку DNS/RDAP, оценим риски покупателя и продавца за секунду.",
      bhCheckBtn: "Проверить →",
      bhToggleDetails: "Параметры сделки ▾",
      bhToggleEvidence: "+ Скриншот / переписка (AI) ▾",
      bcPickScreenshot: "Прикрепить скриншот профиля / чата",
      bcEvidenceTextLabel: "Текст объявления или переписки (для AI/эвристик)",
      brLimitedTitle: "Площадка скрыла профиль — усильте проверку скриншотом или перепиской",
      brLimitedBadge: "AI-допроверка",
      brLimitedDesc: "Instagram, TikTok и закрытые профили блокируют серверные запросы. Загрузите скриншот аккаунта или вставьте текст переписки с продавцом — VeriFlow проверит накрутку, давление, P2P-переводы и фишинг.",
      brRecheckBtn: "Проверить скриншот / переписку →",
      brAiTitle: "AI-разбор скриншота и переписки",
      brReviewsTitle: "Анализ реальных отзывов",
      sellerLoginBtn: "Войти / Облако",
      sellerLogoutBtn: "Выйти",
      srSaveBtn: "Сохранить правила в облако",
      siApiKeyLabel: "Merchant API Key (X-API-Key)",
      siCopyBtn: "Копировать",
      siRotateBtn: "Обновить",
      siSaveWebhookBtn: "Сохранить URL",
      siTestWebhookBtn: "Отправить тестовый Webhook",
      sauthTitle: "Облачный кабинет продавца (Render + Firebase)",
      sauthLoginTab: "Вход",
      sauthRegisterTab: "Регистрация",
      sauthNameLabel: "Название магазина / Имя",
      sauthPassLabel: "Пароль (от 6 символов)",
      bcSellerPrice: "Цена продавца",
      bcMarketPrice: "Рыночная цена",
      bcCurrency: "Валюта",
      bcAge: "Возраст (дн.)",
      bcReviews: "Отзывов",
      bcRating: "Рейтинг (0–5)",
      bcEmail: "Email продавца (если есть)",
      bcPrepay: "Требует 100% предоплату",
      bcNoPickup: "Отказ от самовывоза",
      bcPersonalCard: "Перевод на личную карту (P2P)",
      bcStockPhotos: "Подозрение на стоковые фото",
      bhHowTitle: "Как это работает?",
      bhSampleTitle: "Пример результата проверки",
      bhSampleBadge: "Низкий риск",
      bhSampleTag1: "Возраст 410 дн.",
      bhSampleTag2: "148 отзывов · 4.9",
      bhSampleTag3: "0 жалоб в базе",
      bhSampleBtn: "Открыть полный отчёт →",
      bhTipsTitle: "Советы для безопасных покупок",
      bhTipsDesc: "Чек-листы для маркетплейсов, соцсетей и крипто-площадок перед оплатой.",
      bhTipsBtn: "Читать советы →",
      bhProTitle: "Больше возможностей с Pro",
      bhProBtn: "Попробовать Pro →",

      brTitle: "Результат проверки URL / продавца",
      brNewCheck: "← На главную",
      brTrustLabel: "Индекс доверия",
      brBuyerRiskKpi: "Риск покупателя",
      brSellerRiskKpi: "Риск продавца",
      brComplaintsKpi: "Жалобы базы",
      brFactsTitle: "Результаты разбора сайта (DNS / RDAP / URL)",
      brBuyerRisksTitle: "Риски для покупателя",
      brSellerRisksTitle: "Риски для продавца / площадки",
      brTabOverview: "Обзор",
      brTabDetails: "Все факторы",
      brTabRecs: "Рекомендации",
      brFeedbackHint: "Обновите репутацию продавца в базе сообщества:",
      brReportScam: "Сообщить об обмане",
      brConfirmTrust: "Подтвердить надёжность",

      bhHistTitle: "История проверок",
      bhHistSubtitle: "Сохранённые отчёты по продавцам и жалобы сообщества.",
      bhHistClear: "Очистить историю",
      guideTitle: "Советы и гайд по проверке магазинов",
      guideSubtitle: "6 категорий магазинов, чек-листы перед оплатой и разборы популярных схем.",
      guideSafeTitle: "Признаки надёжного магазина",
      guideRedTitle: "Красные флаги",
      guideChecklistTitle: "Интерактивный чек-лист перед оплатой",
      guideResetBtn: "Сбросить",
      guideRulesTitle: "Связанные правила VeriFlow",
      guideRulesDesc: "Какие правила срабатывают при риске в этой категории.",

      sellerConsoleSub: "Консоль продавца",
      sellerHelpTitle: "Нужна помощь?",
      sellerHelpDesc: "Свяжитесь с командой VeriFlow или изучите документацию.",
      sellerHelpBtn: "Центр поддержки",
      sellerStoreName: "Мой магазин ⌄",
      sellerDemoBadge: "ДЕМО-ДАННЫЕ",

      soTitle: "Обзор безопасности",
      soSubtitle: "Мониторинг заказов, ML-скоринг и оперативный разбор подозрительных операций.",
      soTestOrderBtn: "+ Тестовый заказ",
      soBarTitle: "Активность проверок",
      soDonutTitle: "Решения по заказам",
      soRecentTitle: "Последние подозрительные заказы",
      soSeeAllBtn: "Смотреть все →",

      colOrder: "Заказ",
      colCustomer: "Клиент",
      colAmount: "Сумма",
      colRisk: "Риск",
      colSignals: "Сигналы",
      colDecision: "Решение",

      stTitle: "Транзакции",
      stSubtitle: "Все проверенные заказы магазина с фильтрацией по статусу, сумме и уровню риска.",
      stPeriodAll: "Период: Все",
      stPeriodToday: "Сегодня",
      stPeriod7d: "7 дней",
      stAmountAll: "Сумма: Любая",
      stRiskAll: "Риск: Любой",
      stResetBtn: "Сбросить",

      smBackBtn: "← К списку заказов",
      smInfoTitle: "Информация о заказе",
      smRiskTitle: "Индикаторы риска",
      smRiskScoreLabel: "Итоговый скор риска",
      smSellerRisksTitle: "Риски для продавца",
      smBuyerRisksTitle: "Риски со стороны покупателя / сделки",
      smApproveBtn: "✓ Разрешить",
      smBlockBtn: "⊘ Отклонить",
      smReviewBtn: "Оставить на проверке",

      srTitle: "Правила защиты",
      srSubtitle: "Управление политикой автоматической блокировки, порогом риска и весами 7 правил.",
      srToggleAllTitle: "Проверять все заказы",
      srToggleAllDesc: "Каждый входящий платёж проходит ML + Rules оценку до списания.",
      srToggleBlockTitle: "Автоматически блокировать высокий риск",
      srToggleBlockDesc: "Отклонять платежи при превышении порога блокировки.",
      srToggleReviewTitle: "Отправлять средний риск на ручную проверку",
      srToggleReviewDesc: "Заказы в серой зоне попадают в очередь «Проверка вручную».",
      srThresholdLabel: "Порог риска для блокировки:",
      srWeightsTitle: "Настройка весов 7 правил VeriFlow",

      saTitle: "Аналитика и аудит сессии",
      saSubtitle: "Журнал действий в консоли, статистика модулей и зафиксированные IP.",
      saExportBtn: "Экспорт CSV",
      saLogTitle: "Хронология событий",
      actColTime: "Время",
      actColModule: "Модуль",
      actColAction: "Действие",
      actColDetails: "Детали",

      siTitle: "Интеграции и архитектура",
      siSubtitle: "Подключение платёжного провайдера, Webhook / API и 100% Rust стек VeriFlow.",
      archRepoBtn: "Открыть репозиторий GitHub",
      siProviderTitle: "Платёжный провайдер",
      siProviderDesc: "Передача токенов 3-D Secure и BIN-данных напрямую в Rust scoring endpoint.",
      siConnectBtn: "Подключить провайдера",
      siWebhookBadge: "Подключено",
      scorerBackendToggle: "Локальный Rust API (127.0.0.1:8000)",
      archStackTitle: "Технологический стек (100% Rust)",
      archQuickstartTitle: "Локальный запуск",

      ipgTitle: "Настройки и IP Guard",
      ipgSubtitle: "Защита входа по доверенным IP-адресам и 6-значное подтверждение новых сетей.",
      ipgSimTitle: "Проверка IP при входе",
      ipgIpLabel: "IP-адрес",
      ipgCountryLabel: "Страна",
      ipgPresetTrusted: "Доверенный IP",
      ipgPresetUnknown: "Незнакомый IP (DE)",
      ipgRunBtn: "Симулировать вход",
      ipgWarnTitle: "Обнаружен вход с нового IP-адреса",
      ipgVerifyBtn: "Подтвердить IP",
      ipgTrustedTitle: "Доверенные IP-адреса",
      ipgTrustedDesc: "Можно отозвать любой адрес, кроме последнего активного.",

      simModalTitle: "Тестовый заказ (ML + 7 правил)",
      txAmount: "Сумма (сом)",
      txCurrency: "Валюта",
      txCategory: "Категория",
      txCity: "Город доставки",
      txItems: "Товаров",
      txCardCountry: "Страна карты",
      txIpCountry: "Страна IP",
      txVelocity: "Попыток (10 мин)",
      txAccountAge: "Возраст (дн.)",
      txHour: "Час (0-23)",
      txNewDevice: "Новое устройство",
      txSubmitBtn: "Рассчитать и добавить заказ",
      supportModalTitle: "Центр поддержки — Команда VeriFlow",
      supportModalDesc: "Команда разработки двухконтурной антифрод-платформы на Rust:",
      buyerSheetTitle: "Профиль и сеть сессии",
      buyerSheetIpLabel: "Текущий IP",
      sellerSheetTitle: "Навигация консоли",
    },
    en: {
      pageTitle: "VeriFlow — Deal Verification & Anti-Fraud Platform",
      gwBrandSub: "Dual-Role Security Platform",
      gwPill: "Two-Sided Transaction Protection",
      gwTitle: "Choose Your VeriFlow Mode",
      gwSubtitle: "Live storefront & social seller verification for buyers + merchant risk & order triage for businesses.",
      gwBuyerKicker: "FOR BUYERS",
      gwBuyerTitle: "I am a Buyer",
      gwBuyerDesc: "Inspect any website or social handle using live DNS, RDAP domain age, and dual-sided risk analysis before paying.",
      gwBuyerBtn: "Enter as Buyer →",
      gwSellerKicker: "FOR MERCHANTS & RISK TEAMS",
      gwSellerTitle: "I am a Seller / Business",
      gwSellerDesc: "Real-time order monitoring, manual review queue, protection rules, webhooks, and IP Guard account security.",
      gwSellerBtn: "Enter as Seller →",
      switchRoleBtn: "Switch Role",

      bhPill: "For buyers",
      bhTitleLine1: "Check any store",
      bhTitlePre: "before ",
      bhTitleAccent: "buying",
      bhSubtitle: "Paste any URL, domain, or @handle — run live DNS/RDAP inspection and evaluate both buyer and seller risks.",
      bhCheckBtn: "Check →",
      bhToggleDetails: "Deal Details ▾",
      bhToggleEvidence: "+ Screenshot / Chat (AI) ▾",
      bcPickScreenshot: "Attach profile / chat screenshot",
      bcEvidenceTextLabel: "Listing or chat text (for AI/heuristics)",
      brLimitedTitle: "Platform hid profile — enhance check with screenshot or chat text",
      brLimitedBadge: "AI Verify",
      brLimitedDesc: "Instagram, TikTok, and closed profiles block automated scraping. Upload an account screenshot or paste chat text — VeriFlow checks engagement, pressure, P2P traps, and phishing.",
      brRecheckBtn: "Verify Screenshot / Chat →",
      brAiTitle: "AI Screenshot & Chat Analysis",
      brReviewsTitle: "Parsed Reviews Analysis",
      sellerLoginBtn: "Sign In / Cloud",
      sellerLogoutBtn: "Log Out",
      srSaveBtn: "Save Rules to Cloud",
      siApiKeyLabel: "Merchant API Key (X-API-Key)",
      siCopyBtn: "Copy",
      siRotateBtn: "Rotate",
      siSaveWebhookBtn: "Save URL",
      siTestWebhookBtn: "Send Test Webhook",
      sauthTitle: "Merchant Cloud Console (Render + Firebase)",
      sauthLoginTab: "Sign In",
      sauthRegisterTab: "Register",
      sauthNameLabel: "Store Name / Full Name",
      sauthPassLabel: "Password (6+ chars)",
      bcSellerPrice: "Seller Price",
      bcMarketPrice: "Market Price",
      bcCurrency: "Currency",
      bcAge: "Age (days)",
      bcReviews: "Reviews",
      bcRating: "Rating (0–5)",
      bcEmail: "Seller Email (optional)",
      bcPrepay: "Requires 100% prepayment",
      bcNoPickup: "Refuses pickup",
      bcPersonalCard: "Personal card transfer (P2P)",
      bcStockPhotos: "Stock photos suspected",
      bhHowTitle: "How It Works",
      bhSampleTitle: "Sample Verification Report",
      bhSampleBadge: "Low Risk",
      bhSampleTag1: "410d tenure",
      bhSampleTag2: "148 reviews · 4.9",
      bhSampleTag3: "0 complaints",
      bhSampleBtn: "Open Full Report →",
      bhTipsTitle: "Safe Shopping Playbooks",
      bhTipsDesc: "Pre-payment checklists for marketplaces, social shops, and crypto desks.",
      bhTipsBtn: "Read Tips →",
      bhProTitle: "Unlock More with Pro",
      bhProBtn: "Try Pro →",

      brTitle: "URL & Seller Verification Report",
      brNewCheck: "← Home",
      brTrustLabel: "Trust Score",
      brBuyerRiskKpi: "Buyer Risk",
      brSellerRiskKpi: "Seller Risk",
      brComplaintsKpi: "Reports",
      brFactsTitle: "Extracted Site Facts (DNS / RDAP / URL)",
      brBuyerRisksTitle: "Buyer Risks",
      brSellerRisksTitle: "Seller & Platform Risks",
      brTabOverview: "Overview",
      brTabDetails: "All Factors",
      brTabRecs: "Recommendations",
      brFeedbackHint: "Update this seller's community reputation:",
      brReportScam: "Report Scam",
      brConfirmTrust: "Confirm Trust",

      bhHistTitle: "Verification History",
      bhHistSubtitle: "Saved seller checks and community scam reports.",
      bhHistClear: "Clear History",
      guideTitle: "Safe Shopping Guide & Checklists",
      guideSubtitle: "6 store verticals, interactive buyer checklists, and VeriFlow rule mapping.",
      guideSafeTitle: "Safe Signs",
      guideRedTitle: "Red Flags",
      guideChecklistTitle: "Pre-Payment Checklist",
      guideResetBtn: "Reset",
      guideRulesTitle: "Mapped VeriFlow Rules",
      guideRulesDesc: "Signals triggered by risk patterns in this category.",

      sellerConsoleSub: "Merchant Console",
      sellerHelpTitle: "Need Help?",
      sellerHelpDesc: "Reach out to the VeriFlow team or explore docs.",
      sellerHelpBtn: "Support Center",
      sellerStoreName: "My Store ⌄",
      sellerDemoBadge: "DEMO DATA",

      soTitle: "Security Overview",
      soSubtitle: "Live order monitoring, ML risk scoring, and suspicious transaction triage.",
      soTestOrderBtn: "+ Test Order",
      soBarTitle: "Check Activity",
      soDonutTitle: "Order Decisions",
      soRecentTitle: "Recent Suspicious Orders",
      soSeeAllBtn: "View All →",

      colOrder: "Order",
      colCustomer: "Customer",
      colAmount: "Amount",
      colRisk: "Risk",
      colSignals: "Signals",
      colDecision: "Decision",

      stTitle: "Transactions",
      stSubtitle: "All checked store orders filtered by status, amount, and risk level.",
      stPeriodAll: "Period: All",
      stPeriodToday: "Today",
      stPeriod7d: "7 Days",
      stAmountAll: "Amount: Any",
      stRiskAll: "Risk: Any",
      stResetBtn: "Reset",

      smBackBtn: "← Back to Orders",
      smInfoTitle: "Order Information",
      smRiskTitle: "Risk Indicators",
      smRiskScoreLabel: "Final Risk Score",
      smSellerRisksTitle: "Seller Risks",
      smBuyerRisksTitle: "Buyer / Counterparty Risks",
      smApproveBtn: "✓ Approve",
      smBlockBtn: "⊘ Decline",
      smReviewBtn: "Keep in Review",

      srTitle: "Protection Rules",
      srSubtitle: "Configure auto-block policies, risk threshold, and 7 rule weights.",
      srToggleAllTitle: "Check all orders",
      srToggleAllDesc: "Every checkout passes ML + Rules scoring before capture.",
      srToggleBlockTitle: "Auto-block high risk",
      srToggleBlockDesc: "Automatically decline orders above the block threshold.",
      srToggleReviewTitle: "Send medium risk to manual review",
      srToggleReviewDesc: "Borderline orders enter the Manual Review queue.",
      srThresholdLabel: "Block risk threshold:",
      srWeightsTitle: "7 VeriFlow Rule Weights",

      saTitle: "Analytics & Session Audit",
      saSubtitle: "Console action log, module usage breakdown, and sign-in IPs.",
      saExportBtn: "Export CSV",
      saLogTitle: "Chronological Action Log",
      actColTime: "Time",
      actColModule: "Module",
      actColAction: "Action",
      actColDetails: "Details",

      siTitle: "Integrations & Architecture",
      siSubtitle: "Payment gateway setup, Webhook / API, and 100% Rust VeriFlow stack.",
      archRepoBtn: "Open GitHub Repository",
      siProviderTitle: "Payment Provider",
      siProviderDesc: "Stream 3-DS tokens and BIN metadata directly into the Rust scoring endpoint.",
      siConnectBtn: "Connect Provider",
      siWebhookBadge: "Connected",
      scorerBackendToggle: "Local Rust API (127.0.0.1:8000)",
      archStackTitle: "Technology Stack (100% Rust)",
      archQuickstartTitle: "Local Quickstart",

      ipgTitle: "Settings & IP Guard",
      ipgSubtitle: "Trusted IP enforcement and 6-digit confirmation for unfamiliar networks.",
      ipgSimTitle: "Sign-In IP Simulation",
      ipgIpLabel: "IP Address",
      ipgCountryLabel: "Country",
      ipgPresetTrusted: "Trusted IP",
      ipgPresetUnknown: "Unknown IP (DE)",
      ipgRunBtn: "Simulate Login",
      ipgWarnTitle: "Sign-in from unfamiliar IP detected",
      ipgVerifyBtn: "Verify IP",
      ipgTrustedTitle: "Trusted IP Addresses",
      ipgTrustedDesc: "Revoke any address except the last remaining trusted IP.",

      simModalTitle: "Test Order (ML + 7 Rules)",
      txAmount: "Amount",
      txCurrency: "Currency",
      txCategory: "Category",
      txCity: "Delivery City",
      txItems: "Items",
      txCardCountry: "Card Country",
      txIpCountry: "IP Country",
      txVelocity: "Attempts (10m)",
      txAccountAge: "Age (days)",
      txHour: "Hour (0-23)",
      txNewDevice: "New Device",
      txSubmitBtn: "Score & Add Order",
      supportModalTitle: "Support Center — VeriFlow Team",
      supportModalDesc: "Engineering team behind the Rust dual-role platform:",
      buyerSheetTitle: "Session Profile & Network",
      buyerSheetIpLabel: "Current IP",
      sellerSheetTitle: "Console Navigation",
    },
  };

  const BUYER_NAV_ITEMS = [
    { id: "buyer-home", ru: "Главная", en: "Home", mobRu: "Главная", mobEn: "Home" },
    { id: "buyer-result", ru: "Проверка", en: "Check", mobRu: "Проверка", mobEn: "Check" },
    { id: "buyer-history", ru: "История проверок", en: "History", mobRu: "История", mobEn: "History" },
    { id: "buyer-tips", ru: "Советы", en: "Tips", mobRu: "Советы", mobEn: "Tips" },
  ];

  const SELLER_NAV_ITEMS = [
    { id: "seller-overview", ru: "Обзор", en: "Overview", mobRu: "Обзор", mobEn: "Overview" },
    { id: "seller-transactions", ru: "Транзакции", en: "Transactions", mobRu: "Заказы", mobEn: "Orders" },
    { id: "seller-manual", ru: "Проверка вручную", en: "Manual Review", mobRu: "Проверка", mobEn: "Review" },
    { id: "seller-rules", ru: "Правила защиты", en: "Rules" },
    { id: "seller-analytics", ru: "Аналитика", en: "Analytics" },
    { id: "seller-integrations", ru: "Интеграции", en: "Integrations" },
    { id: "seller-settings", ru: "Настройки", en: "Settings" },
  ];

  const BUYER_PLATFORMS = [
    { id: "instagram", label: "Instagram", color: "#D6249F", badge: null },
    { id: "telegram", label: "Telegram", color: "#26A5E4", badge: "TG" },
    { id: "wildberries", label: "Wildberries", color: "#CB11AB", badge: "WB" },
    { id: "ozon", label: "OZON", color: "#005BFF", badge: "OZ" },
    { id: "aliexpress", label: "AliExpress", color: "#FF4747", badge: "AE" },
    { id: "other", label: "•••", color: "#6E6567", badge: null },
  ];

  function renderBuyerPlatforms() {
    const row = document.getElementById("bh-platforms-row");
    clearNode(row);
    for (const p of BUYER_PLATFORMS) {
      const btn = el("button", "platform-pill" + (state.platform === p.id ? " is-active" : ""));
      btn.type = "button";
      if (p.id === "instagram") btn.appendChild(createInstagramIcon());
      else if (p.badge) {
        const dot = el("span", "mono", p.badge);
        dot.style.color = p.color;
        dot.style.fontWeight = "700";
        dot.style.fontSize = "10px";
        btn.appendChild(dot);
      }
      btn.appendChild(el("span", "", p.label));
      btn.addEventListener("click", () => {
        state.platform = p.id;
        renderBuyerPlatforms();
      });
      row.appendChild(btn);
    }
  }

  function renderBuyerHomeBlocks() {
    const lang = state.lang;
    const howSteps = [
      { num: "01", ruT: "Вставьте ссылку", enT: "Paste URL", ruD: "Сайт, Instagram, Telegram или WB/Ozon", enD: "Site, Instagram, Telegram, or marketplace" },
      { num: "02", ruT: "DNS / RDAP / AI", enT: "DNS / RDAP / AI", ruD: "Возраст домена, IP, ML и 7 правил", enD: "Domain age, IP, ML & 7 rules" },
      { num: "03", ruT: "Двойной отчёт", enT: "Dual Report", ruD: "Риски покупателя и продавца", enD: "Buyer & seller risk breakdown" },
    ];
    const howEl = document.getElementById("bh-how-steps");
    clearNode(howEl);
    howSteps.forEach((s, idx) => {
      const box = el("div", "how-step-box");
      box.appendChild(el("div", "how-step-num", s.num));
      box.appendChild(el("div", "how-step-title", lang === "ru" ? s.ruT : s.enT));
      box.appendChild(el("div", "how-step-desc", lang === "ru" ? s.ruD : s.enD));
      howEl.appendChild(box);
      if (idx < howSteps.length - 1) howEl.appendChild(el("div", "how-arrow", "↓"));
    });

    const advData = [
      { ruT: "Живой DNS и RDAP", enT: "Live DNS & RDAP", ruD: "Реальный возраст домена и страна сервера.", enD: "Real domain age and server country." },
      { ruT: "Двухсторонний скоринг", enT: "Dual-Sided Risks", ruD: "Риски и для покупателя, и для площадки.", enD: "Assesses both buyer and seller risks." },
      { ruT: "Защита от P2P", enT: "P2P Guard", ruD: "Предупреждаем о переводах на личную карту.", enD: "Flags personal card transfer traps." },
      { ruT: "Без данных карты", enT: "Zero Card Input", ruD: "Анализ только публичных данных.", enD: "Only public signals inspected." },
    ];
    const advEl = document.getElementById("bh-advantages");
    clearNode(advEl);
    for (const a of advData) {
      const card = el("div", "card stack-sm");
      card.appendChild(el("div", "card-title", lang === "ru" ? a.ruT : a.enT));
      card.appendChild(el("p", "card-subtitle", lang === "ru" ? a.ruD : a.enD));
      advEl.appendChild(card);
    }

    const proList = document.getElementById("bh-pro-checks");
    clearNode(proList);
    const checks = lang === "ru"
      ? ["Мониторинг заказов в реальном времени", "Ручная проверка и 7 правил защиты", "API, Webhook и IP Guard"]
      : ["Real-time checkout monitoring", "Manual review queue & 7 rules", "Webhook / API & IP Guard"];
    for (const c of checks) proList.appendChild(el("li", "", "✓ " + c));
  }

  function renderBuyerHistory() {
    const box = document.getElementById("buyer-history-list");
    clearNode(box);
    const lang = state.lang;
    if (state.history.length === 0) {
      box.appendChild(el("div", "empty-box", lang === "ru" ? "История проверок пуста." : "No checks yet."));
      return;
    }
    for (const item of state.history) {
      const row = el("div", "history-row");
      const left = el("div", "stack-sm");
      left.appendChild(el("div", "card-title mono", item.targetInput));
      left.appendChild(el("div", "card-subtitle mono", `${item.platform} · ${item.createdAt}`));
      const right = el("div", "trust-badge-row");
      right.appendChild(el("span", "mini-tag mono", `${item.trustScore}/100`));
      right.appendChild(el("span", "badge " + (item.verdict === "SCAM" ? "badge-block" : item.verdict === "CAUTION" ? "badge-review" : "badge-approve"), item.verdict));
      row.appendChild(left);
      row.appendChild(right);
      row.addEventListener("click", () => {
        state.currentReport = item;
        renderBuyerReport();
        switchBuyerTab("buyer-result");
      });
      box.appendChild(row);
    }
  }

  /* ================= 6-CATEGORY GUIDE & BLOG ================= */
  const GUIDE_DATA = [
    { id: "marketplaces", tabRu: "Маркетплейсы", tabEn: "Marketplaces", titleRu: "Маркетплейсы (WB, Ozon, Amazon)", titleEn: "Marketplaces", descRu: "Остерегайтесь фишинговых ссылок и увода оплаты в мессенджеры.", descEn: "Watch for phishing clones and off-platform payment links.", safeRu: ["Оплата внутри приложения площадки.", "Реальные отзывы с фото."], safeEn: ["Checkout inside official app.", "Verified buyer photo reviews."], redRu: ["Увод в Telegram для «скидки».", "Домен .xyz / w1ldberries."], redEn: ["Moves chat to Telegram.", "Lookalike .xyz domains."], checklistRu: ["Проверить домен в адресной строке.", "Отказаться от предоплаты на карту."], checklistEn: ["Verify exact hostname.", "Refuse off-platform P2P prepayment."], rules: [{ code: "GEO_MISMATCH", ru: "Фишинговые шлюзы часто на чужих IP.", en: "Phishing checkouts host on foreign IPs." }] },
    { id: "electronics", tabRu: "Электроника", tabEn: "Electronics", titleRu: "Электроника и смартфоны", titleEn: "Electronics & Phones", descRu: "Флагманы со скидкой 60–70% — главный признак скама.", descEn: "60–70% flagship discounts signal non-delivery scams.", safeRu: ["Проверка IMEI до оплаты.", "Цена в пределах 10–15% от рынка."], safeEn: ["IMEI inspection before pay.", "Price within 10–15% of retail."], redRu: ["Скидка -70% «конфискат».", "Отказ от самовывоза."], redEn: ["-70% 'customs clearance'.", "Refuses local pickup."], checklistRu: ["Сравнить цену с 3 магазинами.", "Не вносить бронь до осмотра."], checklistEn: ["Compare 3 retailers.", "Never pay deposit before inspection."], rules: [{ code: "PRICE_ANOMALY", ru: "Скидка >= 40% добавляет +22..+34 к риску.", en: "Discount >= 40% adds +22..+34 risk." }] },
    { id: "digital_goods", tabRu: "Цифровые товары", tabEn: "Digital Goods", titleRu: "Ключи игр и подписки", titleEn: "Digital Keys & Gaming", descRu: "Невозвратные переводы без гарантии валидности ключа.", descEn: "Irreversible payments with invalid key risk.", safeRu: ["Авторизованный дистрибьютор.", "Указан регион активации."], safeEn: ["Authorized reseller.", "Region terms disclosed."], redRu: ["Оплата только криптой.", "Карты $100 за $25."], redEn: ["Crypto-only checkout.", "$100 cards for $25."], checklistRu: ["Использовать виртуальную карту.", "Проверить регион ключа."], checklistEn: ["Use capped virtual card.", "Confirm activation region."], rules: [{ code: "VELOCITY_SPIKE", ru: "Серия попыток за 10 мин блокируется.", en: "Rapid bursts trigger velocity block." }] },
    { id: "social_commerce", tabRu: "Instagram / TG", tabEn: "Social Shops", titleRu: "Магазины в Instagram и Telegram", titleEn: "Instagram & Telegram Shops", descRu: "Перевод на карту физлица лишает банковского чарджбэка.", descEn: "P2P personal card transfers forfeit chargeback rights.", safeRu: ["Есть сайт с онлайн-кассой.", "Доступен самовывоз."], safeEn: ["Official site with receipts.", "Pickup available."], redRu: ["Частая смена ника аккаунта.", "Закрыты комментарии."], redEn: ["Frequent username changes.", "Comments disabled."], checklistRu: ["Проверить историю ников.", "Сделать обратный поиск фото."], checklistEn: ["Check rename history.", "Reverse-search product photos."], rules: [{ code: "PERSONAL_CARD_TRANSFER", ru: "P2P-перевод добавляет +20 баллов.", en: "Personal card transfer adds +20." }] },
    { id: "crypto_p2p", tabRu: "Крипто и P2P", tabEn: "Crypto & P2P", titleRu: "Криптообменники и P2P", titleEn: "Crypto & P2P", descRu: "Треугольный фрод и невозвратные переводы.", descEn: "Triangular P2P fraud and irreversible settlement.", safeRu: ["Сделка внутри эскроу биржи.", "ФИО совпадает с KYC."], safeEn: ["Inside exchange escrow.", "Bank name matches KYC."], redRu: ["Курс на 10% выгоднее биржи.", "Перевод третьему лицу."], redEn: ["10% better than spot.", "Third-party bank recipient."], checklistRu: ["Проверить KYC получателя.", "Сделать малый тест."], checklistEn: ["Match KYC recipient.", "Start with small test."], rules: [{ code: "NEW_ACCOUNT_HIGH_RISK", ru: "Свежие аккаунты в crypto проверяются строже.", en: "Fresh crypto accounts flagged." }] },
    { id: "crossborder_saas", tabRu: "Бутики и SaaS", tabEn: "Boutiques & SaaS", titleRu: "Зарубежные бутики и SaaS", titleEn: "Cross-Border & SaaS", descRu: "Скрытые подписки и клоны люксовых сайтов.", descEn: "Hidden recurring billing and cloned boutiques.", safeRu: ["Отмена подписки в 1 клик.", "Stripe / Adyen эквайринг."], safeEn: ["1-click cancel.", "Stripe / Adyen gateway."], redRu: ["Триал $1 -> списание $79/мес.", "Домен младше месяца."], redEn: ["$1 trial -> $79/mo charge.", "Domain under 30 days."], checklistRu: ["Привязать виртуальную карту.", "Проверить Refund Policy."], checklistEn: ["Use virtual card.", "Read Refund Policy."], rules: [{ code: "NEW_DEVICE_FOREIGN_IP", ru: "Новое устройство + чужой IP.", en: "New device + foreign IP." }] },
  ];

  function renderGuideAndBlog() {
    const lang = state.lang;
    const catBox = document.getElementById("guide-categories");
    clearNode(catBox);
    for (const c of GUIDE_DATA) {
      const btn = el("button", "cat-pill" + (c.id === state.activeGuideCat ? " is-active" : ""), lang === "ru" ? c.tabRu : c.tabEn);
      btn.type = "button";
      btn.addEventListener("click", () => {
        state.activeGuideCat = c.id;
        renderGuideAndBlog();
      });
      catBox.appendChild(btn);
    }

    const cat = GUIDE_DATA.find((c) => c.id === state.activeGuideCat) || GUIDE_DATA[0];
    document.getElementById("guide-cat-title").textContent = lang === "ru" ? cat.titleRu : cat.titleEn;
    document.getElementById("guide-cat-desc").textContent = lang === "ru" ? cat.descRu : cat.descEn;

    const safeEl = document.getElementById("guide-safe-list");
    clearNode(safeEl);
    for (const s of lang === "ru" ? cat.safeRu : cat.safeEn) safeEl.appendChild(el("li", "", s));

    const redEl = document.getElementById("guide-red-list");
    clearNode(redEl);
    for (const r of lang === "ru" ? cat.redRu : cat.redEn) redEl.appendChild(el("li", "", r));

    const items = lang === "ru" ? cat.checklistRu : cat.checklistEn;
    const checked = state.checklist[cat.id] || {};
    const chkEl = document.getElementById("guide-checklist");
    clearNode(chkEl);
    let done = 0;
    items.forEach((txt, idx) => {
      const isDone = Boolean(checked[idx]);
      if (isDone) done += 1;
      const row = el("label", "check-row" + (isDone ? " is-checked" : ""));
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = isDone;
      cb.addEventListener("change", () => {
        if (!state.checklist[cat.id]) state.checklist[cat.id] = {};
        state.checklist[cat.id][idx] = cb.checked;
        saveJson(CHECKLIST_KEY, state.checklist);
        renderGuideAndBlog();
      });
      row.appendChild(cb);
      row.appendChild(el("span", "", txt));
      chkEl.appendChild(row);
    });
    document.getElementById("guide-progress").textContent = `${done} / ${items.length}`;

    const rulesEl = document.getElementById("guide-rules-list");
    clearNode(rulesEl);
    for (const r of cat.rules) {
      const box = el("div", "rule-map-item");
      box.appendChild(el("div", "rule-code", r.code));
      box.appendChild(el("p", "rule-note", lang === "ru" ? r.ru : r.en));
      rulesEl.appendChild(box);
    }

    const blogEl = document.getElementById("blog-articles-grid");
    clearNode(blogEl);
    const articles = [
      { tag: "P2P", ruT: "Почему P2P на карту не защищён чарджбэком", enT: "Why P2P transfers forfeit chargebacks", ruB: "Перевод физлицу не считается покупкой в банке — используйте 3-D Secure эквайринг.", enB: "Direct card transfers bypass merchant acquiring." },
      { tag: "PHISHING", ruT: "Как распознать клон WB и Ozon", enT: "Spotting marketplace lookalikes", ruB: "Проверяйте домен без лишних дефисов, punycode xn-- и зон .xyz/.top.", enB: "Check for hyphens, xn-- punycode, and .xyz/.top." },
      { tag: "PRICING", ruT: "Скидка -70% на новый iPhone", enT: "-70% flagship pricing traps", ruB: "Ликвидная электроника не продаётся вдвое ниже опта.", enB: "New flagships never sell far below wholesale." },
    ];
    for (const a of articles) {
      const card = el("article", "blog-card");
      card.appendChild(el("span", "blog-tag", a.tag));
      card.appendChild(el("h3", "card-title", lang === "ru" ? a.ruT : a.enT));
      card.appendChild(el("p", "card-subtitle", lang === "ru" ? a.ruB : a.enB));
      blogEl.appendChild(card);
    }
  }

  /* ================= SELLER VIEWS ================= */
  function statusBadgeNode(status, lang) {
    const upper = status.toUpperCase();
    const cls = upper === "BLOCK" ? "badge-block" : upper === "REVIEW" ? "badge-review" : "badge-approve";
    const text = lang === "ru" ? (upper === "BLOCK" ? "Заблокирован" : upper === "REVIEW" ? "На проверке" : "Одобрен") : (upper === "BLOCK" ? "Blocked" : upper === "REVIEW" ? "Review" : "Approved");
    return el("span", "badge " + cls, text);
  }

  function renderOrderRow(order, lang) {
    const tr = document.createElement("tr");
    tr.addEventListener("click", () => {
      state.selectedOrderId = order.id;
      renderSellerManual();
      switchSellerTab("seller-manual");
    });

    const tdOrder = document.createElement("td");
    tdOrder.appendChild(el("div", "mono", order.id));
    tdOrder.appendChild(el("div", "card-subtitle", lang === "ru" ? order.date : order.dateEn));
    tr.appendChild(tdOrder);

    const tdCust = document.createElement("td");
    tdCust.appendChild(el("div", "", order.customer));
    tdCust.appendChild(el("div", "card-subtitle", order.city));
    tr.appendChild(tdCust);

    tr.appendChild(el("td", "mono", `${order.amount.toLocaleString("ru-RU")} ${order.currency}`));

    const tdRisk = el("td", "mono", `${order.risk}%`);
    tdRisk.style.fontWeight = "700";
    tdRisk.style.color = order.risk >= 70 ? "#B92D2D" : order.risk >= 40 ? "#B56A10" : "#216E39";
    tr.appendChild(tdRisk);

    const tdSig = document.createElement("td");
    const sigWrap = el("div", "presets-row");
    (lang === "ru" ? order.signalsRu : order.signalsEn).slice(0, 2).forEach((s) => sigWrap.appendChild(el("span", "mini-tag", s)));
    tdSig.appendChild(sigWrap);
    tr.appendChild(tdSig);

    const tdDec = document.createElement("td");
    tdDec.appendChild(statusBadgeNode(order.status, lang));
    tr.appendChild(tdDec);

    return tr;
  }

  function renderOrderCard(order, lang) {
    const card = el("div", "mobile-order-card");
    card.addEventListener("click", () => {
      state.selectedOrderId = order.id;
      renderSellerManual();
      switchSellerTab("seller-manual");
    });

    const top = el("div", "mobile-order-top");
    top.appendChild(el("span", "mono card-title", order.id));
    top.appendChild(statusBadgeNode(order.status, lang));
    card.appendChild(top);

    const mid = el("div", "mobile-order-mid");
    mid.appendChild(el("span", "break-all", `${order.customer} · ${order.city}`));
    mid.appendChild(el("span", "mono", `${order.amount.toLocaleString("ru-RU")} ${order.currency}`));
    card.appendChild(mid);

    const bot = el("div", "mobile-order-mid");
    const sigs = (lang === "ru" ? order.signalsRu : order.signalsEn).slice(0, 2).join(" · ");
    bot.appendChild(el("span", "card-subtitle", sigs));
    const rTag = el("span", "mono", `${order.risk}%`);
    rTag.style.fontWeight = "700";
    rTag.style.color = order.risk >= 70 ? "#B92D2D" : order.risk >= 40 ? "#B56A10" : "#216E39";
    bot.appendChild(rTag);
    card.appendChild(bot);

    return card;
  }

  function renderSellerOverview() {
    const lang = state.lang;
    const total = state.orders.length;
    const review = state.orders.filter((o) => o.status === "REVIEW").length;
    const blocked = state.orders.filter((o) => o.status === "BLOCK").length;
    const approved = state.orders.filter((o) => o.status === "APPROVE").length;

    const kpiGrid = document.getElementById("so-kpi-grid");
    clearNode(kpiGrid);
    [
      { ru: "Проверено заказов", en: "Orders Checked", val: total, cls: "" },
      { ru: "На проверке", en: "In Review", val: review, cls: "color:#B56A10" },
      { ru: "Заблокировано", en: "Blocked", val: blocked, cls: "color:#B92D2D" },
      { ru: "Нужна проверка", en: "Needs Review", val: review, cls: "color:#6B242B" },
    ].forEach((k) => {
      const card = el("div", "card stack-sm");
      card.appendChild(el("div", "uppercase-label", lang === "ru" ? k.ru : k.en));
      const v = el("div", "trust-big-num mono", String(k.val));
      v.setAttribute("style", "font-size:28px;" + k.cls);
      card.appendChild(v);
      kpiGrid.appendChild(card);
    });

    const leg = document.getElementById("so-bar-legend");
    clearNode(leg);
    [{ color: "#216E39", ru: "Одобрено", en: "Approved" }, { color: "#B56A10", ru: "Проверка", en: "Review" }, { color: "#B92D2D", ru: "Блок", en: "Blocked" }].forEach((item) => {
      const span = el("span", "legend-item");
      const dot = el("span", "legend-dot");
      dot.style.backgroundColor = item.color;
      span.appendChild(dot);
      span.appendChild(el("span", "", lang === "ru" ? item.ru : item.en));
      leg.appendChild(span);
    });

    const barWrap = document.getElementById("so-bar-chart");
    clearNode(barWrap);
    if (total === 0) {
      barWrap.appendChild(el("div", "empty-box", lang === "ru" ? "Пока нет проверенных заказов. Создайте первый через «+ Тестовый заказ»." : "No checked orders yet. Create one via «+ Test Order»."));
    } else {
      const byDate = {};
      for (const o of state.orders) {
        const lbl = lang === "ru" ? o.date : o.dateEn;
        if (!byDate[lbl]) byDate[lbl] = { label: lbl, a: 0, r: 0, b: 0 };
        if (o.status === "APPROVE") byDate[lbl].a += 1;
        else if (o.status === "REVIEW") byDate[lbl].r += 1;
        else byDate[lbl].b += 1;
      }
      const days = Object.values(byDate).slice(0, 5);
      const maxDay = Math.max(1, ...days.map((d) => d.a + d.r + d.b));
      const scale = 110 / maxDay;
      const svg = svgEl("svg", { width: "440", height: "160", viewBox: "0 0 440 160" });
      days.forEach((d, idx) => {
        const x = 28 + idx * 82;
        const hA = d.a * scale;
        const hR = d.r * scale;
        const hB = d.b * scale;
        const yA = 130 - hA;
        const yR = yA - hR;
        const yB = yR - hB;
        svg.appendChild(svgEl("rect", { x, y: yA, width: 32, height: hA, rx: 3, fill: "#216E39" }));
        svg.appendChild(svgEl("rect", { x, y: yR, width: 32, height: hR, rx: 3, fill: "#B56A10" }));
        svg.appendChild(svgEl("rect", { x, y: yB, width: 32, height: hB, rx: 3, fill: "#B92D2D" }));
        const txt = svgEl("text", { x: x + 16, y: 150, "text-anchor": "middle", "font-size": "11", fill: "#6E6567" });
        txt.textContent = d.label;
        svg.appendChild(txt);
      });
      barWrap.appendChild(svg);
    }

    const donutWrap = document.getElementById("so-donut-chart");
    clearNode(donutWrap);
    const dSvg = svgEl("svg", { width: "130", height: "130", viewBox: "0 0 130 130" });
    const r = 46;
    const c = 2 * Math.PI * r;
    const sum = Math.max(1, total);
    let offset = 0;
    [{ count: approved, color: "#216E39" }, { count: review, color: "#B56A10" }, { count: blocked, color: "#B92D2D" }].forEach((s) => {
      const len = (s.count / sum) * c;
      if (len > 0) {
        dSvg.appendChild(svgEl("circle", { cx: 65, cy: 65, r, fill: "none", stroke: s.color, "stroke-width": 16, "stroke-dasharray": `${len} ${c - len}`, "stroke-dashoffset": -offset, transform: "rotate(-90 65 65)" }));
        offset += len;
      }
    });
    const centerTxt = svgEl("text", { x: 65, y: 70, "text-anchor": "middle", "font-size": "18", "font-weight": "700", fill: "#1D191A" });
    centerTxt.textContent = String(total);
    dSvg.appendChild(centerTxt);
    donutWrap.appendChild(dSvg);

    const dLeg = el("div", "stack-sm");
    dLeg.appendChild(el("div", "mono", `${lang === "ru" ? "Одобрено" : "Approved"}: ${approved}`));
    dLeg.appendChild(el("div", "mono", `${lang === "ru" ? "На проверке" : "Review"}: ${review}`));
    dLeg.appendChild(el("div", "mono", `${lang === "ru" ? "Заблокировано" : "Blocked"}: ${blocked}`));
    donutWrap.appendChild(dLeg);

    const tbody = document.getElementById("so-suspicious-tbody");
    clearNode(tbody);
    const cardsBox = document.getElementById("so-suspicious-cards");
    clearNode(cardsBox);
    const suspicious = state.orders.filter((o) => o.status !== "APPROVE").slice(0, 4);
    if (suspicious.length === 0) {
      const tr = document.createElement("tr");
      const td = el("td", "card-subtitle", lang === "ru" ? "Подозрительных заказов пока нет." : "No suspicious orders yet.");
      td.colSpan = 6;
      tr.appendChild(td);
      tbody.appendChild(tr);
      cardsBox.appendChild(el("div", "empty-box", lang === "ru" ? "Подозрительных заказов пока нет." : "No suspicious orders yet."));
    } else {
      suspicious.forEach((o) => {
        tbody.appendChild(renderOrderRow(o, lang));
        cardsBox.appendChild(renderOrderCard(o, lang));
      });
    }
  }

  function renderSellerTransactions() {
    const lang = state.lang;
    const counts = {
      ALL: state.orders.length,
      APPROVE: state.orders.filter((o) => o.status === "APPROVE").length,
      REVIEW: state.orders.filter((o) => o.status === "REVIEW").length,
      BLOCK: state.orders.filter((o) => o.status === "BLOCK").length,
    };
    const tabsEl = document.getElementById("st-status-tabs");
    clearNode(tabsEl);
    [{ id: "ALL", ru: "Все", en: "All" }, { id: "APPROVE", ru: "Одобренные", en: "Approved" }, { id: "REVIEW", ru: "На проверке", en: "In Review" }, { id: "BLOCK", ru: "Заблокированные", en: "Blocked" }].forEach((t) => {
      const btn = el("button", "subtab-btn" + (state.txFilter === t.id ? " is-active" : ""), `${lang === "ru" ? t.ru : t.en} (${counts[t.id]})`);
      btn.type = "button";
      btn.addEventListener("click", () => {
        state.txFilter = t.id;
        state.txPage = 1;
        renderSellerTransactions();
      });
      tabsEl.appendChild(btn);
    });

    const filtered = state.orders.filter((o) => {
      if (state.txFilter !== "ALL" && o.status !== state.txFilter) return false;
      if (state.txPeriod === "today" && !o.isToday) return false;
      if (state.txAmountFilter !== "all" && o.amount < Number(state.txAmountFilter)) return false;
      if (state.txRiskFilter !== "all" && o.risk < Number(state.txRiskFilter)) return false;
      if (state.txSearch) {
        const q = state.txSearch.toLowerCase();
        if (!o.id.toLowerCase().includes(q) && !o.customer.toLowerCase().includes(q) && !o.city.toLowerCase().includes(q)) return false;
      }
      return true;
    });

    const perPage = 5;
    const maxPage = Math.max(1, Math.ceil(filtered.length / perPage));
    if (state.txPage > maxPage) state.txPage = maxPage;
    const slice = filtered.slice((state.txPage - 1) * perPage, state.txPage * perPage);

    const tbody = document.getElementById("st-tbody");
    clearNode(tbody);
    const cardsBox = document.getElementById("st-order-cards");
    clearNode(cardsBox);
    if (slice.length === 0) {
      const tr = document.createElement("tr");
      const td = el("td", "card-subtitle", lang === "ru" ? "Заказы по фильтрам не найдены." : "No matching orders.");
      td.colSpan = 6;
      tr.appendChild(td);
      tbody.appendChild(tr);
      cardsBox.appendChild(el("div", "empty-box", lang === "ru" ? "Заказы по фильтрам не найдены." : "No matching orders."));
    } else {
      slice.forEach((o) => {
        tbody.appendChild(renderOrderRow(o, lang));
        cardsBox.appendChild(renderOrderCard(o, lang));
      });
    }
    document.getElementById("st-page-info").textContent = `${state.txPage} / ${maxPage}`;
  }

  function renderSellerManual() {
    const lang = state.lang;
    const order = state.orders.find((o) => o.id === state.selectedOrderId) || state.orders[0];
    if (!order) {
      document.getElementById("sm-order-title").textContent = lang === "ru" ? "Нет выбранного заказа" : "No order selected";
      document.getElementById("sm-order-meta").textContent = lang === "ru" ? "Добавьте заказ через «+ Тестовый заказ»." : "Add an order via «+ Test Order».";
      const badge = document.getElementById("sm-status-badge");
      badge.className = "badge";
      badge.textContent = "—";
      clearNode(document.getElementById("sm-order-info"));
      document.getElementById("sm-risk-score").textContent = "0%";
      const bar = document.getElementById("sm-risk-bar");
      bar.style.width = "0%";
      bar.className = "progress-fill";
      clearNode(document.getElementById("sm-risk-indicators"));
      const whyBox = document.getElementById("sm-why-reasons");
      clearNode(whyBox);
      whyBox.appendChild(el("div", "empty-box", lang === "ru" ? "Нет данных для разбора." : "No order data to review."));
      const buyerBox = document.getElementById("sm-buyer-reasons");
      clearNode(buyerBox);
      buyerBox.appendChild(el("div", "empty-box", lang === "ru" ? "Нет данных для разбора." : "No order data to review."));
      return;
    }

    document.getElementById("sm-order-title").textContent = (lang === "ru" ? "Заказ " : "Order ") + order.id;
    document.getElementById("sm-order-meta").textContent = `${lang === "ru" ? order.date : order.dateEn} · ${order.amount.toLocaleString("ru-RU")} ${order.currency}`;

    const badge = document.getElementById("sm-status-badge");
    const freshBadge = statusBadgeNode(order.status, lang);
    badge.className = freshBadge.className;
    badge.textContent = freshBadge.textContent;

    const infoDl = document.getElementById("sm-order-info");
    clearNode(infoDl);
    [
      [lang === "ru" ? "Покупатель" : "Customer", order.customer],
      [lang === "ru" ? "Товаров" : "Items", String(order.items)],
      [lang === "ru" ? "Город доставки" : "Delivery City", order.city],
      [lang === "ru" ? "Оплата" : "Payment", lang === "ru" ? order.paymentMethod : order.paymentMethodEn],
      [lang === "ru" ? "IP и страна" : "IP & Country", `${order.ip} (${order.ipCountry})`],
      [lang === "ru" ? "Страна карты" : "Card Country", order.cardCountry],
    ].forEach(([dt, dd]) => {
      const wrap = document.createElement("div");
      wrap.appendChild(el("dt", "", dt));
      wrap.appendChild(el("dd", "mono", dd));
      infoDl.appendChild(wrap);
    });

    document.getElementById("sm-risk-score").textContent = `${order.risk}%`;
    const bar = document.getElementById("sm-risk-bar");
    bar.style.width = `${order.risk}%`;
    bar.className = "progress-fill " + (order.risk >= 70 ? "fill-block" : order.risk >= 40 ? "fill-review" : "fill-approve");

    const indBox = document.getElementById("sm-risk-indicators");
    clearNode(indBox);
    indBox.appendChild(el("div", "mini-tag mono", `ML: ${order.mlScore.toFixed(1)} · Rule: ${order.ruleScore.toFixed(1)}`));
    indBox.appendChild(el("div", "mini-tag mono", (lang === "ru" ? "Неудачных попыток: " : "Failed attempts: ") + order.failedAttempts));

    const whyBox = document.getElementById("sm-why-reasons");
    clearNode(whyBox);
    if (order.reasons.length === 0) {
      whyBox.appendChild(el("div", "empty-box", lang === "ru" ? "Факторов риска для продавца нет." : "No seller risk factors."));
    } else {
      for (const r of order.reasons) {
        const card = el("div", "factor-item");
        const head = el("div", "factor-head");
        const left = el("div", "factor-left");
        left.appendChild(el("span", "source-tag", r.source));
        left.appendChild(el("span", "factor-title", lang === "ru" ? r.ru : r.en));
        head.appendChild(left);
        head.appendChild(el("span", "factor-impact mono", `+${r.impact}`));
        card.appendChild(head);
        whyBox.appendChild(card);
      }
    }

    const buyerBox = document.getElementById("sm-buyer-reasons");
    clearNode(buyerBox);
    const bList = order.buyerSideRisks || [];
    if (bList.length === 0) {
      buyerBox.appendChild(el("div", "empty-box", lang === "ru" ? "Риски со стороны покупателя не выявлены." : "No buyer-side risks flagged."));
    } else {
      for (const r of bList) {
        const card = el("div", "factor-item");
        const head = el("div", "factor-head");
        const left = el("div", "factor-left");
        left.appendChild(el("span", "source-tag", r.source));
        left.appendChild(el("span", "factor-title", lang === "ru" ? r.ru : r.en));
        head.appendChild(left);
        head.appendChild(el("span", "factor-impact mono", `+${r.impact}`));
        card.appendChild(head);
        buyerBox.appendChild(card);
      }
    }
  }

  function mapBackendTxToUi(tx) {
    const dt = tx.created_at ? new Date(tx.created_at) : new Date();
    const dateRu = isNaN(dt.getTime()) ? "Сегодня" : dt.toLocaleDateString("ru-RU", { day: "numeric", month: "short" });
    const dateEn = isNaN(dt.getTime()) ? "Today" : dt.toLocaleDateString("en-US", { day: "numeric", month: "short" });
    const reasons = (tx.reasons || []).map((r) => ({
      source: r.source || "RULE",
      impact: r.impact || 0,
      ru: r.title_ru || r.code || "",
      en: r.title_en || r.code || "",
    }));
    const buyerSideRisks = [];
    if (tx.is_new_device) {
      buyerSideRisks.push({ source: "RULE", impact: 18, ru: "Риск несанкционированной оплаты с нового устройства", en: "Unauthorized payment risk from new device" });
    }
    if (tx.geo_mismatch) {
      buyerSideRisks.push({ source: "RULE", impact: 20, ru: `ГЕО-расхождение карты и IP (${tx.card_country} -> ${tx.ip_country})`, en: `Card vs IP geo mismatch (${tx.card_country} -> ${tx.ip_country})` });
    }
    const todayStr = new Date().toISOString().slice(0, 10);
    return {
      id: tx.order_number || tx.id,
      backendId: tx.id,
      date: dateRu,
      dateEn,
      isToday: (tx.created_at || "").slice(0, 10) === todayStr,
      customer: tx.user_email || "—",
      city: tx.delivery_city || "г. Бишкек",
      items: tx.items_count || 1,
      amount: tx.amount || 0,
      currency: tx.currency === "KGS" ? "сом" : (tx.currency || "KGS"),
      paymentMethod: tx.payment_method || "Банковская карта",
      paymentMethodEn: tx.payment_method || "Bank Card",
      cardCountry: tx.card_country || "KG",
      ip: tx.ip_address || "—",
      ipCountry: tx.ip_country || "KG",
      isNewDevice: Boolean(tx.is_new_device),
      failedAttempts: tx.velocity_10m || tx.failed_attempts || 0,
      risk: Math.round(tx.risk_score || 0),
      mlScore: tx.ml_score || 0,
      ruleScore: tx.rule_score || 0,
      status: tx.final_status || tx.verdict || "REVIEW",
      signalsRu: reasons.length ? reasons.slice(0, 2).map((r) => r.ru) : ["Чистый заказ"],
      signalsEn: reasons.length ? reasons.slice(0, 2).map((r) => r.en) : ["Clean Order"],
      reasons,
      buyerSideRisks,
    };
  }

  async function apiAuthFetch(path, options) {
    const token = state.sellerAuth && state.sellerAuth.id_token;
    const headers = Object.assign({ "Content-Type": "application/json" }, (options && options.headers) || {});
    if (token) headers["Authorization"] = `Bearer ${token}`;
    const resp = await fetch(`${getApiBase()}${path}`, Object.assign({}, options, { headers }));
    if (resp.status === 401 && state.sellerAuth) {
      logoutSellerCloud();
    }
    return resp;
  }

  function updateSellerAuthUi() {
    const pill = document.getElementById("seller-auth-pill");
    const loginBtn = document.getElementById("btn-open-seller-auth");
    const logoutBtn = document.getElementById("btn-seller-logout");
    const lang = state.lang;
    if (state.sellerAuth && state.sellerAuth.user) {
      pill.textContent = `${state.sellerAuth.user.email} · Cloud`;
      pill.className = "status-pill mono is-online hide-mobile";
      loginBtn.classList.add("is-hidden");
      logoutBtn.classList.remove("is-hidden");
    } else {
      pill.textContent = lang === "ru" ? "Гость · Rust API" : "Guest · Rust API";
      pill.className = "status-pill mono hide-mobile";
      loginBtn.classList.remove("is-hidden");
      logoutBtn.classList.add("is-hidden");
    }
    renderSellerIntegrations();
  }

  function renderSellerIntegrations() {
    const keyInput = document.getElementById("si-api-key");
    const curlPre = document.getElementById("si-curl-example");
    const whUrlInput = document.getElementById("si-webhook-url");
    const provBadge = document.getElementById("si-provider-badge");
    const whBadge = document.getElementById("si-webhook-badge");
    const lang = state.lang;

    const apiKey = state.sellerSettings.merchantApiKey || "";
    if (keyInput) {
      keyInput.value = apiKey || (lang === "ru" ? "Войдите в облако для выпуска ключа" : "Sign in to issue API key");
    }
    if (whUrlInput && state.sellerSettings.webhookUrl) {
      whUrlInput.value = state.sellerSettings.webhookUrl;
    }
    if (provBadge) {
      provBadge.className = state.sellerSettings.providerConnected ? "badge badge-approve" : "badge badge-review";
      provBadge.textContent = state.sellerSettings.providerConnected
        ? (lang === "ru" ? "Подключено" : "Connected")
        : (lang === "ru" ? "Ожидает подключения" : "Pending");
    }
    if (whBadge) {
      whBadge.className = state.sellerSettings.webhookConnected ? "badge badge-approve" : "badge badge-review";
      whBadge.textContent = state.sellerSettings.webhookConnected
        ? (lang === "ru" ? "Подключено" : "Connected")
        : (lang === "ru" ? "Отключено" : "Disabled");
    }
    if (curlPre) {
      const shownKey = apiKey || "vf_live_YOUR_MERCHANT_KEY";
      curlPre.textContent =
`curl -X POST ${getApiBase()}/webhook/orders \\
  -H "Content-Type: application/json" \\
  -H "X-API-Key: ${shownKey}" \\
  -d '{"amount":12900,"currency":"KGS","card_bin":"427600","card_last4":"4242","card_country":"US","ip_address":"203.0.113.10","ip_country":"KG","device_id":"dev-1","is_new_device":true,"user_email":"buyer@example.com","account_age_days":2,"merchant_category":"electronics"}'`;
    }
  }

  async function loadSellerCloudData() {
    if (!state.sellerAuth || !state.sellerAuth.id_token) {
      updateSellerAuthUi();
      return;
    }
    try {
      const [txRes, setRes, ipsRes, actRes] = await Promise.all([
        apiAuthFetch("/seller/transactions"),
        apiAuthFetch("/settings"),
        apiAuthFetch("/auth/trusted-ips"),
        apiAuthFetch("/activity"),
      ]);
      if (txRes.ok) {
        const list = await txRes.json();
        state.orders = Array.isArray(list) ? list.map(mapBackendTxToUi) : [];
        if (state.orders.length > 0 && !state.selectedOrderId) {
          state.selectedOrderId = state.orders[0].id;
        }
      }
      if (setRes.ok) {
        const cfg = await setRes.json();
        state.sellerFullSettings = cfg;
        state.sellerSettings.checkAll = cfg.check_all_orders !== false;
        state.sellerSettings.autoBlock = cfg.auto_block_high_risk !== false;
        state.sellerSettings.mediumReview = cfg.send_medium_to_review !== false;
        state.sellerSettings.blockThreshold = cfg.block_threshold || 80;
        state.sellerSettings.providerConnected = Boolean(cfg.payment_provider_connected);
        state.sellerSettings.webhookConnected = cfg.webhook_connected !== false;
        state.sellerSettings.webhookUrl = cfg.webhook_url || state.sellerSettings.webhookUrl;
        state.sellerSettings.merchantApiKey = cfg.merchant_api_key || "";
        state.sellerSettings.webhookSecret = cfg.webhook_secret || "";
        if (Array.isArray(cfg.rules_config)) {
          state.sellerSettings.rules = cfg.rules_config.map((r) => ({
            code: r.code,
            weight: r.weight,
            enabled: r.enabled,
            ru: r.name_ru,
            en: r.name_en,
          }));
        }
        document.getElementById("sr-check-all").checked = state.sellerSettings.checkAll;
        document.getElementById("sr-auto-block").checked = state.sellerSettings.autoBlock;
        document.getElementById("sr-medium-review").checked = state.sellerSettings.mediumReview;
        document.getElementById("sr-block-threshold").value = String(state.sellerSettings.blockThreshold);
      }
      if (ipsRes.ok) {
        const ipsData = await ipsRes.json();
        if (Array.isArray(ipsData.trusted_ips)) {
          state.trustedIps = ipsData.trusted_ips;
          saveJson(TRUSTED_IPS_KEY, state.trustedIps);
        }
      }
      if (actRes.ok) {
        const actData = await actRes.json();
        if (Array.isArray(actData.logs)) {
          state.auditLogs = actData.logs.map((l) => ({
            time: (l.created_at || "").slice(11, 19) || "—",
            module: l.module || "cloud",
            action: l.action || "",
            details: l.details || "",
          }));
        }
      }
      updateSellerAuthUi();
      renderSellerOverview();
      renderSellerTransactions();
      renderSellerManual();
      renderSellerRules();
      renderSellerAnalytics();
      renderTrustedIps();
    } catch (_) {}
  }

  async function saveSellerCloudSettings() {
    const statusEl = document.getElementById("sr-save-status");
    const lang = state.lang;
    if (!state.sellerAuth || !state.sellerAuth.id_token) {
      if (statusEl) statusEl.textContent = lang === "ru" ? "Настройки применены локально (войдите для облака)." : "Applied locally (sign in for cloud sync).";
      return;
    }
    const base = state.sellerFullSettings || {
      review_threshold: 40,
      block_threshold: 80,
      ml_weight: 0.55,
      rule_weight: 0.45,
      rules_config: [],
    };
    const whUrl = (document.getElementById("si-webhook-url")?.value || "").trim() || state.sellerSettings.webhookUrl;
    state.sellerSettings.webhookUrl = whUrl;

    const mergedRules = (base.rules_config && base.rules_config.length ? base.rules_config : state.sellerSettings.rules).map((orig) => {
      const uiRule = state.sellerSettings.rules.find((r) => r.code === orig.code);
      return {
        code: orig.code,
        enabled: uiRule && uiRule.enabled !== undefined ? uiRule.enabled : (orig.enabled !== undefined ? orig.enabled : true),
        weight: uiRule ? Number(uiRule.weight) : (orig.weight || 20),
        name_ru: orig.name_ru || (uiRule && uiRule.ru) || orig.code,
        name_en: orig.name_en || (uiRule && uiRule.en) || orig.code,
        desc_ru: orig.desc_ru || "",
        desc_en: orig.desc_en || "",
      };
    });

    const payload = {
      review_threshold: Math.min(Number(base.review_threshold || 40), Math.max(10, Number(state.sellerSettings.blockThreshold) - 5)),
      block_threshold: Number(state.sellerSettings.blockThreshold) || 80,
      ml_weight: Number(base.ml_weight || 0.55),
      rule_weight: Number(base.rule_weight || 0.45),
      rules_config: mergedRules,
      check_all_orders: Boolean(state.sellerSettings.checkAll),
      auto_block_high_risk: Boolean(state.sellerSettings.autoBlock),
      send_medium_to_review: Boolean(state.sellerSettings.mediumReview),
      payment_provider_connected: Boolean(state.sellerSettings.providerConnected),
      webhook_connected: Boolean(state.sellerSettings.webhookConnected),
      webhook_url: whUrl,
      merchant_api_key: state.sellerSettings.merchantApiKey || base.merchant_api_key || "",
      webhook_secret: state.sellerSettings.webhookSecret || base.webhook_secret || "",
    };

    try {
      const resp = await apiAuthFetch("/settings", {
        method: "PUT",
        body: JSON.stringify(payload),
      });
      if (resp.ok) {
        state.sellerFullSettings = await resp.json();
        renderSellerIntegrations();
        if (statusEl) statusEl.textContent = lang === "ru" ? "Сохранено в облако Firestore." : "Saved to Firestore cloud.";
      } else {
        const err = await resp.json().catch(() => ({}));
        if (statusEl) statusEl.textContent = err.error || "Error saving settings";
      }
    } catch (_) {
      if (statusEl) statusEl.textContent = lang === "ru" ? "Ошибка сети при сохранении." : "Network error while saving.";
    }
  }

  async function applyManualDecision(newStatus) {
    const order = state.orders.find((o) => o.id === state.selectedOrderId);
    if (!order) return;
    if (state.sellerAuth && state.sellerAuth.id_token && order.backendId && !order.backendId.startsWith("PUBTX-")) {
      try {
        const resp = await apiAuthFetch(`/seller/transactions/${encodeURIComponent(order.backendId)}/decision`, {
          method: "PATCH",
          body: JSON.stringify({ decision: newStatus, note: `Manual decision from Portal: ${newStatus}` }),
        });
        if (resp.ok) {
          const updated = mapBackendTxToUi(await resp.json());
          state.orders = state.orders.map((o) => (o.id === order.id ? updated : o));
        } else {
          order.status = newStatus;
        }
      } catch (_) {
        order.status = newStatus;
      }
    } else {
      order.status = newStatus;
      saveJson(ORDERS_KEY, state.orders);
    }
    logAudit("seller_manual", "override_decision", `${order.id} -> ${newStatus}`);
    renderSellerManual();
    renderSellerOverview();
    renderSellerTransactions();
  }

  function renderSellerRules() {
    const lang = state.lang;
    const box = document.getElementById("sr-rules-weights");
    clearNode(box);
    state.sellerSettings.rules.forEach((rule) => {
      const row = el("div", "trusted-ip-row");
      const left = el("div", "stack-sm");
      left.appendChild(el("span", "card-title", lang === "ru" ? rule.ru : rule.en));
      left.appendChild(el("span", "rule-code", rule.code));
      const inp = document.createElement("input");
      inp.type = "number";
      inp.inputMode = "decimal";
      inp.min = "0";
      inp.max = "100";
      inp.value = String(rule.weight);
      inp.className = "input mono";
      inp.style.width = "84px";
      inp.addEventListener("change", () => {
        rule.weight = Math.max(0, Math.min(100, Number(inp.value) || 0));
        logAudit("seller_rules", "update_weight", `${rule.code} = ${rule.weight}`);
      });
      row.appendChild(left);
      row.appendChild(inp);
      box.appendChild(row);
    });
  }

  function renderSellerAnalytics() {
    const lang = state.lang;
    const tbody = document.getElementById("sa-log-tbody");
    clearNode(tbody);
    const cardsBox = document.getElementById("sa-log-cards");
    clearNode(cardsBox);
    if (state.auditLogs.length === 0) {
      const tr = document.createElement("tr");
      const td = el("td", "card-subtitle", lang === "ru" ? "Журнал действий пока пуст." : "Activity log is empty.");
      td.colSpan = 4;
      tr.appendChild(td);
      tbody.appendChild(tr);
      cardsBox.appendChild(el("div", "empty-box", lang === "ru" ? "Журнал действий пока пуст." : "Activity log is empty."));
      return;
    }
    for (const row of state.auditLogs) {
      const tr = document.createElement("tr");
      tr.appendChild(el("td", "mono", row.time));
      tr.appendChild(el("td", "mono", row.module));
      tr.appendChild(el("td", "mono", row.action));
      tr.appendChild(el("td", "", row.details));
      tbody.appendChild(tr);

      const card = el("div", "mobile-order-card");
      const top = el("div", "mobile-order-top");
      top.appendChild(el("span", "mono rule-code", row.module));
      top.appendChild(el("span", "mono card-subtitle", row.time));
      card.appendChild(top);
      card.appendChild(el("div", "mono card-title", row.action));
      card.appendChild(el("div", "card-subtitle break-all", row.details));
      cardsBox.appendChild(card);
    }
  }

  /* ================= SIMULATOR MODAL (LIVE RUST API) ================= */
  const TX_CATEGORIES = [
    { value: "electronics", ru: "Электроника", en: "Electronics" },
    { value: "retail", ru: "Ритейл", en: "Retail" },
    { value: "digital_goods", ru: "Цифровые товары", en: "Digital Goods" },
    { value: "crypto_exchange", ru: "Криптобиржа", en: "Crypto" },
  ];
  const RATES = { KGS: 0.0115, USD: 1.0, EUR: 1.08, KZT: 0.0021, RUB: 0.011 };

  async function submitSimOrder() {
    const amount = Math.max(1, parseFloat(document.getElementById("tx-amount").value) || 0);
    if (!amount) {
      document.getElementById("tx-amount").focus();
      return;
    }
    const currency = document.getElementById("tx-currency").value || "KGS";
    const category = document.getElementById("tx-category").value || "electronics";
    const email = document.getElementById("tx-email").value.trim() || "customer@example.com";
    const city = document.getElementById("tx-city").value.trim() || "г. Бишкек";
    const items = Math.max(1, parseInt(document.getElementById("tx-items").value, 10) || 1);
    const cardCountry = document.getElementById("tx-card-country").value.trim().toUpperCase() || "KG";
    const ipCountry = document.getElementById("tx-ip-country").value.trim().toUpperCase() || "KG";
    const velocity = Math.max(0, parseInt(document.getElementById("tx-velocity").value, 10) || 0);
    const age = Math.max(0, parseInt(document.getElementById("tx-age").value, 10) || 0);
    const hourVal = parseInt(document.getElementById("tx-hour").value, 10);
    const hour = isNaN(hourVal) ? new Date().getHours() : Math.min(23, Math.max(0, hourVal));
    const isNewDevice = Boolean(document.getElementById("tx-new-device").checked);

    const submitBtn = document.querySelector("#tx-scorer-form button[type='submit']");
    if (submitBtn) submitBtn.disabled = true;

    const txReq = {
      amount,
      currency,
      card_bin: "427600",
      card_last4: "4242",
      card_country: cardCountry,
      ip_address: state.visitorIp !== "—" ? state.visitorIp : "203.0.113.10",
      ip_country: ipCountry,
      device_id: "portal-sim-device",
      is_new_device: isNewDevice,
      user_email: email,
      account_age_days: age,
      merchant_category: category,
      merchant_name: "Мой магазин",
      transaction_hour: hour,
      simulated_velocity_10m: velocity,
      order_number: "",
      items_count: items,
      delivery_city: city,
      payment_method: "Банковская карта",
      failed_attempts: velocity,
    };

    let createdOrder = null;
    try {
      if (state.sellerAuth && state.sellerAuth.id_token) {
        const resp = await apiAuthFetch("/seller/transactions/analyze", {
          method: "POST",
          body: JSON.stringify(txReq),
        });
        if (resp.ok) {
          createdOrder = mapBackendTxToUi(await resp.json());
        }
      } else {
        const ruleWeights = {};
        for (const r of state.sellerSettings.rules) {
          ruleWeights[r.code] = Number(r.weight);
        }
        const ctrl = new AbortController();
        const t = setTimeout(() => ctrl.abort(), 15000);
        const resp = await fetch(`${getApiBase()}/public/seller/analyze`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            ...txReq,
            block_threshold: state.sellerSettings.blockThreshold,
            auto_block_high_risk: state.sellerSettings.autoBlock,
            send_medium_to_review: state.sellerSettings.mediumReview,
            rule_weights: ruleWeights,
          }),
          signal: ctrl.signal,
        });
        clearTimeout(t);
        if (resp.ok) {
          createdOrder = mapBackendTxToUi(await resp.json());
        }
      }
    } catch (_) {}

    if (submitBtn) submitBtn.disabled = false;

    if (!createdOrder) {
      const amountUsd = amount * (RATES[currency] || 1);
      const geoMismatch = cardCountry !== ipCountry;
      const reasons = [];
      const buyerSideRisks = [];
      let ruleScore = 0;

      if (geoMismatch) {
        ruleScore += 25;
        reasons.push({ source: "RULE", impact: 25, ru: `ГЕО-разрыв: карта ${cardCountry}, IP ${ipCountry}`, en: `Geo mismatch: ${cardCountry} vs ${ipCountry}` });
      }
      if (velocity >= 2) {
        const imp = velocity >= 4 ? 50 : 35;
        ruleScore += imp;
        reasons.push({ source: "RULE", impact: imp, ru: `Серия попыток: ${velocity} за 10 мин`, en: `Velocity: ${velocity} attempts/10m` });
      }
      if (amountUsd >= 1200) {
        ruleScore += 25;
        reasons.push({ source: "RULE", impact: 25, ru: `Крупный чек ($${amountUsd.toFixed(0)})`, en: `High amount ($${amountUsd.toFixed(0)})` });
      }
      if (age <= 7 && (category === "electronics" || category === "crypto_exchange" || category === "digital_goods")) {
        ruleScore += 20;
        reasons.push({ source: "RULE", impact: 20, ru: `Новый аккаунт (${age} дн.)`, en: `Fresh account (${age}d)` });
      }
      if (isNewDevice && geoMismatch) {
        ruleScore += 20;
        reasons.push({ source: "RULE", impact: 20, ru: "Новое устройство + чужой IP", en: "New device + foreign IP" });
        buyerSideRisks.push({ source: "RULE", impact: 18, ru: "Риск несанкционированной оплаты с нового устройства", en: "Unauthorized payment risk from new device" });
      }
      if (isDisposableEmail(email)) {
        ruleScore += 20;
        reasons.push({ source: "RULE", impact: 20, ru: "Одноразовый email", en: "Disposable email" });
      }
      if (hour <= 5 && amountUsd >= 400) {
        ruleScore += 15;
        reasons.push({ source: "RULE", impact: 15, ru: `Ночной заказ (${hour}:00)`, en: `Night order (${hour}:00)` });
      }
      ruleScore = Math.min(100, ruleScore);

      const logit = -1.35 + (geoMismatch ? 1.3 : -0.3) + (velocity >= 2 ? 1.4 : -0.3) + (isNewDevice ? 0.55 : -0.2);
      const mlScore = Math.min(100, Math.max(0, (1 / (1 + Math.exp(-logit))) * 100));
      const threshold = state.sellerSettings.blockThreshold;
      const raw = Math.min(100, Math.max(0, mlScore * 0.55 + ruleScore * 0.45));
      const risk = Math.round(ruleScore >= 75 || mlScore >= 88 ? Math.max(raw, threshold) : raw);
      const status = risk >= threshold && state.sellerSettings.autoBlock ? "BLOCK" : risk >= 35 ? "REVIEW" : "APPROVE";

      const nowDate = new Date();
      createdOrder = {
        id: "#" + (10001 + state.orders.length),
        date: nowDate.toLocaleDateString("ru-RU", { day: "numeric", month: "short" }),
        dateEn: nowDate.toLocaleDateString("en-US", { day: "numeric", month: "short" }),
        isToday: true,
        customer: email,
        city,
        items,
        amount,
        currency: currency === "KGS" ? "сом" : currency,
        paymentMethod: "Банковская карта",
        paymentMethodEn: "Bank Card",
        cardCountry,
        ip: "—",
        ipCountry,
        isNewDevice,
        failedAttempts: velocity,
        risk,
        mlScore,
        ruleScore,
        status,
        signalsRu: reasons.length ? reasons.slice(0, 2).map((r) => r.ru) : ["Чистый заказ"],
        signalsEn: reasons.length ? reasons.slice(0, 2).map((r) => r.en) : ["Clean Order"],
        reasons,
        buyerSideRisks,
      };
    }

    state.orders.unshift(createdOrder);
    if (!state.sellerAuth) {
      saveJson(ORDERS_KEY, state.orders);
    }
    state.selectedOrderId = createdOrder.id;
    logAudit("seller_simulator", "analyze_order", `${createdOrder.id} -> ${createdOrder.status} (${createdOrder.risk}%)`);
    document.getElementById("sim-modal").classList.add("is-hidden");
    renderSellerOverview();
    renderSellerTransactions();
    renderSellerManual();
    switchSellerTab("seller-manual");
  }

  /* ================= SELLER CLOUD AUTH + IP GUARD ================= */
  function openSellerAuthModal(tab) {
    state.sellerAuthMode = tab || "login";
    document.getElementById("sauth-error").classList.add("is-hidden");
    document.getElementById("sauth-ip-step").classList.add("is-hidden");
    document.getElementById("seller-auth-form").classList.remove("is-hidden");
    document.getElementById("sauth-name-wrap").classList.toggle("is-hidden", state.sellerAuthMode !== "register");
    document.querySelectorAll("[data-sauth-tab]").forEach((b) => b.classList.toggle("is-active", b.getAttribute("data-sauth-tab") === state.sellerAuthMode));
    document.getElementById("sauth-submit-btn").textContent =
      state.sellerAuthMode === "register"
        ? (state.lang === "ru" ? "Создать кабинет" : "Create Account")
        : (state.lang === "ru" ? "Войти" : "Sign In");
    document.getElementById("seller-auth-modal").classList.remove("is-hidden");
  }

  async function submitSellerAuthForm(e) {
    e.preventDefault();
    const errBox = document.getElementById("sauth-error");
    errBox.classList.add("is-hidden");
    const email = document.getElementById("sauth-email").value.trim();
    const password = document.getElementById("sauth-password").value;
    const fullName = document.getElementById("sauth-name").value.trim() || "Merchant";
    const btn = document.getElementById("sauth-submit-btn");
    btn.disabled = true;

    try {
      const endpoint = state.sellerAuthMode === "register" ? "/auth/register" : "/auth/login";
      const body = state.sellerAuthMode === "register"
        ? { email, password, full_name: fullName, preferred_role: "seller" }
        : { email, password, preferred_role: "seller" };
      const resp = await fetch(`${getApiBase()}${endpoint}`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      });
      const data = await resp.json().catch(() => ({}));
      if (!resp.ok) {
        errBox.textContent = data.error || `HTTP ${resp.status}`;
        errBox.classList.remove("is-hidden");
        return;
      }
      if (data.status === "IP_CONFIRMATION_REQUIRED") {
        state.sellerIpChallengeId = data.challenge_id;
        document.getElementById("seller-auth-form").classList.add("is-hidden");
        document.getElementById("sauth-ip-step").classList.remove("is-hidden");
        const hint = data.demo_hint_code ? ` (код: ${data.demo_hint_code})` : "";
        document.getElementById("sauth-ip-desc").textContent =
          (state.lang === "ru" ? `Новый IP ${data.detected_ip || ""}. Введите 6-значный код${hint}.` : `New IP ${data.detected_ip || ""}. Enter 6-digit code${hint}.`);
        return;
      }
      if (data.id_token && data.user) {
        state.sellerAuth = { id_token: data.id_token, user: data.user };
        saveSellerAuth(state.sellerAuth);
        document.getElementById("seller-auth-modal").classList.add("is-hidden");
        await loadSellerCloudData();
      }
    } catch (_) {
      errBox.textContent = state.lang === "ru" ? "Не удалось подключиться к серверу." : "Failed to reach API server.";
      errBox.classList.remove("is-hidden");
    } finally {
      btn.disabled = false;
    }
  }

  async function verifySellerIpStep() {
    if (!state.sellerIpChallengeId) return;
    const code = document.getElementById("sauth-ip-code").value.trim();
    const errBox = document.getElementById("sauth-error");
    try {
      const resp = await fetch(`${getApiBase()}/auth/verify-ip`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ challenge_id: state.sellerIpChallengeId, code }),
      });
      const data = await resp.json().catch(() => ({}));
      if (!resp.ok) {
        errBox.textContent = data.error || "Invalid code";
        errBox.classList.remove("is-hidden");
        return;
      }
      state.sellerIpChallengeId = null;
      state.sellerAuth = { id_token: data.id_token, user: data.user };
      saveSellerAuth(state.sellerAuth);
      document.getElementById("seller-auth-modal").classList.add("is-hidden");
      await loadSellerCloudData();
    } catch (_) {}
  }

  function logoutSellerCloud() {
    state.sellerAuth = null;
    state.sellerFullSettings = null;
    state.sellerSettings.merchantApiKey = "";
    state.sellerSettings.webhookSecret = "";
    saveSellerAuth(null);
    updateSellerAuthUi();
  }

  async function testSellerWebhook() {
    const out = document.getElementById("si-webhook-test-result");
    const lang = state.lang;
    out.classList.remove("is-hidden");
    if (!state.sellerAuth || !state.sellerAuth.id_token) {
      out.textContent = lang === "ru" ? "Войдите в облачный кабинет продавца, чтобы отправить реальный тестовый Webhook." : "Sign in to Seller Cloud to send a live test webhook.";
      return;
    }
    const webhookUrl = (document.getElementById("si-webhook-url").value || "").trim();
    out.textContent = lang === "ru" ? "Отправка POST-запроса..." : "Sending POST request...";
    try {
      const resp = await apiAuthFetch("/seller/webhooks/test", {
        method: "POST",
        body: JSON.stringify({
          webhook_url: webhookUrl,
          webhook_secret: state.sellerSettings.webhookSecret || undefined,
        }),
      });
      const data = await resp.json().catch(() => ({}));
      if (!resp.ok) {
        out.textContent = data.error || `HTTP ${resp.status}`;
        return;
      }
      out.textContent = `${data.delivered ? "OK" : "FAILED"} · ${data.message} (${data.latency_ms} ms)`;
    } catch (_) {
      out.textContent = lang === "ru" ? "Сетевая ошибка при проверке Webhook." : "Network error testing webhook.";
    }
  }

  async function rotateSellerApiKey() {
    if (!state.sellerAuth || !state.sellerAuth.id_token) {
      openSellerAuthModal("login");
      return;
    }
    try {
      const resp = await apiAuthFetch("/seller/api-key/rotate", { method: "POST" });
      if (resp.ok) {
        const data = await resp.json();
        state.sellerSettings.merchantApiKey = data.merchant_api_key;
        state.sellerSettings.webhookSecret = data.webhook_secret;
        renderSellerIntegrations();
      }
    } catch (_) {}
  }

  /* ================= IP GUARD, TEAM, ARCH ================= */
  function renderTrustedIps() {
    const box = document.getElementById("ipg-trusted-list");
    clearNode(box);
    const lang = state.lang;
    if (state.trustedIps.length === 0) {
      box.appendChild(el("div", "empty-box", lang === "ru" ? "Список доверенных IP пока пуст." : "No trusted IPs saved yet."));
      return;
    }
    state.trustedIps.forEach((ip) => {
      const row = el("div", "trusted-ip-row");
      row.appendChild(el("span", "mono", ip));
      const btn = el("button", "btn-ghost", lang === "ru" ? "Отозвать" : "Revoke");
      btn.type = "button";
      btn.disabled = state.trustedIps.length <= 1;
      btn.addEventListener("click", async () => {
        if (state.trustedIps.length <= 1) return;
        if (state.sellerAuth && state.sellerAuth.id_token) {
          try {
            const resp = await apiAuthFetch(`/auth/trusted-ips/${encodeURIComponent(ip)}`, { method: "DELETE" });
            if (resp.ok) {
              const d = await resp.json();
              if (Array.isArray(d.trusted_ips)) {
                state.trustedIps = d.trusted_ips;
                saveJson(TRUSTED_IPS_KEY, state.trustedIps);
                renderTrustedIps();
                return;
              }
            }
          } catch (_) {}
        }
        state.trustedIps = state.trustedIps.filter((item) => item !== ip);
        saveJson(TRUSTED_IPS_KEY, state.trustedIps);
        logAudit("ip_guard", "revoke_ip", ip);
        renderTrustedIps();
      });
      row.appendChild(btn);
      box.appendChild(row);
    });
  }

  function simulateIpGuardLogin() {
    const ip = document.getElementById("ipg-ip-input").value.trim();
    const country = document.getElementById("ipg-country-input").value.trim().toUpperCase() || "UN";
    const statusBox = document.getElementById("ipg-status-box");
    const challengeBox = document.getElementById("ipg-challenge-box");
    const lang = state.lang;
    if (!ip) return;

    if (state.trustedIps.includes(ip)) {
      state.activeChallenge = null;
      challengeBox.classList.add("is-hidden");
      statusBox.textContent = lang === "ru" ? `AUTHENTICATED: IP ${ip} (${country}) доверенный.` : `AUTHENTICATED: ${ip} (${country}) trusted.`;
      statusBox.className = "subpanel subpanel-safe safe-text mono";
    } else {
      const code = String(Math.floor(100000 + Math.random() * 900000));
      state.activeChallenge = { ip, country, code };
      statusBox.textContent = lang === "ru" ? `IP_CONFIRMATION_REQUIRED: Незнакомый IP ${ip} (${country}).` : `IP_CONFIRMATION_REQUIRED: Unknown IP ${ip} (${country}).`;
      statusBox.className = "subpanel subpanel-risk risk-text mono";
      document.getElementById("ipg-challenge-desc").textContent = lang === "ru" ? `Введите 6-значный код (${code}) для ${ip}.` : `Enter 6-digit code (${code}) for ${ip}.`;
      document.getElementById("ipg-code-input").value = "";
      challengeBox.classList.remove("is-hidden");
    }
  }

  function verifyIpChallenge() {
    if (!state.activeChallenge) return;
    const entered = document.getElementById("ipg-code-input").value.trim();
    if (entered !== state.activeChallenge.code) return;
    if (!state.trustedIps.includes(state.activeChallenge.ip)) {
      state.trustedIps.push(state.activeChallenge.ip);
      saveJson(TRUSTED_IPS_KEY, state.trustedIps);
    }
    const confirmed = state.activeChallenge.ip;
    state.activeChallenge = null;
    document.getElementById("ipg-challenge-box").classList.add("is-hidden");
    const statusBox = document.getElementById("ipg-status-box");
    statusBox.textContent = `VERIFIED: ${confirmed}`;
    statusBox.className = "subpanel subpanel-safe safe-text mono";
    logAudit("ip_guard", "verify_ip", confirmed);
    renderTrustedIps();
  }

  function renderArchAndTeam() {
    const lang = state.lang;
    const stackList = document.getElementById("arch-stack-list");
    clearNode(stackList);
    [
      ["Backend API", "Rust · Axum 0.7 · Tokio · Tower-HTTP"],
      ["TLS & Adapters", "Reqwest 0.12 Rustls · WB/TG/RDAP/DNS · OpenPhish"],
      ["AI & ML Scorer", "Gemini Vision / Rust Heuristics · 24 Stumps + Logistic"],
      ["Frontend", "Leptos 0.6 CSR · WASM · PWA + GitHub Pages Portal"],
      ["Auth & DB", "Firebase Auth REST · Cloud Firestore REST v1"],
    ].forEach(([l, t]) => {
      const row = el("div", "stack-row");
      row.appendChild(el("span", "stack-layer", l));
      row.appendChild(el("span", "stack-tech mono", t));
      stackList.appendChild(row);
    });

    const teamEl = document.getElementById("support-team-grid");
    clearNode(teamEl);
    [
      ["Жанара", "@batinmaster", "Project Manager"],
      ["Сальма", "@salma_nazar", "Designer (UI/UX)"],
      ["Бегимай", "@loatheoncyrillic", "Pitcher"],
      ["Бибол", "@CiLaNiM", lang === "ru" ? "Frontend-разработка" : "Frontend Developer"],
      ["Суля", "@k_d_r_v", lang === "ru" ? "Backend-разработка" : "Backend Developer"],
    ].forEach(([n, h, r]) => {
      const card = el("div", "team-card");
      card.appendChild(el("div", "team-name", n));
      card.appendChild(el("div", "team-handle mono", h));
      card.appendChild(el("div", "team-role", r));
      teamEl.appendChild(card);
    });
  }

  async function refreshVisitorIp() {
    try {
      const resp = await fetch(`${getApiBase()}/network/ip`);
      if (!resp.ok) return;
      const d = await resp.json();
      if (d && d.ip) {
        state.visitorIp = d.ip;
        state.visitorCountry = d.country_code || "UN";
        const label = `${d.ip} · ${state.visitorCountry}`;
        ["gw-ip-badge", "buyer-ip-badge", "seller-ip-badge", "buyer-sheet-ip"].forEach((id) => {
          const node = document.getElementById(id);
          if (node) node.textContent = id === "gw-ip-badge" ? `IP: ${label}` : label;
        });
      }
    } catch (_) {}
  }

  /* ================= NAVIGATION & SHELL SWITCHING ================= */
  function openSellerMenuSheet() {
    document.getElementById("seller-menu-sheet").classList.remove("is-hidden");
  }

  function closeSellerMenuSheet() {
    document.getElementById("seller-menu-sheet").classList.add("is-hidden");
  }

  function openBuyerAccountSheet() {
    const badge = document.getElementById("buyer-ip-badge");
    document.getElementById("buyer-sheet-ip").textContent = badge ? badge.textContent : `${state.visitorIp} · ${state.visitorCountry}`;
    document.getElementById("buyer-account-sheet").classList.remove("is-hidden");
  }

  function closeBuyerAccountSheet() {
    document.getElementById("buyer-account-sheet").classList.add("is-hidden");
  }

  function renderNavs() {
    const lang = state.lang;
    const bDesk = document.getElementById("buyer-desktop-nav");
    const bMob = document.getElementById("buyer-mobile-nav");
    clearNode(bDesk);
    clearNode(bMob);
    for (const item of BUYER_NAV_ITEMS) {
      const lbl = lang === "ru" ? item.ru : item.en;
      const mLbl = lang === "ru" ? (item.mobRu || item.ru) : (item.mobEn || item.en);
      const dBtn = el("button", "buyer-nav-link" + (state.buyerTab === item.id ? " is-active" : ""), lbl);
      dBtn.type = "button";
      dBtn.addEventListener("click", () => switchBuyerTab(item.id));
      bDesk.appendChild(dBtn);

      const mBtn = el("button", "mobile-nav-btn" + (state.buyerTab === item.id ? " is-active" : ""), mLbl);
      mBtn.type = "button";
      mBtn.addEventListener("click", () => switchBuyerTab(item.id));
      bMob.appendChild(mBtn);
    }

    const sSide = document.getElementById("seller-sidebar-nav");
    const sMob = document.getElementById("seller-mobile-nav");
    const sSheet = document.getElementById("seller-sheet-links");
    clearNode(sSide);
    clearNode(sMob);
    clearNode(sSheet);
    SELLER_NAV_ITEMS.forEach((item, idx) => {
      const lbl = lang === "ru" ? item.ru : item.en;
      const sBtn = el("button", "sidebar-link" + (state.sellerTab === item.id ? " is-active" : ""), lbl);
      sBtn.type = "button";
      sBtn.addEventListener("click", () => switchSellerTab(item.id));
      sSide.appendChild(sBtn);

      if (idx < 3) {
        const mLbl = lang === "ru" ? (item.mobRu || item.ru) : (item.mobEn || item.en);
        const mBtn = el("button", "mobile-nav-btn" + (state.sellerTab === item.id ? " is-active" : ""), mLbl);
        mBtn.type = "button";
        mBtn.addEventListener("click", () => switchSellerTab(item.id));
        sMob.appendChild(mBtn);
      } else {
        const shBtn = el("button", "sidebar-link" + (state.sellerTab === item.id ? " is-active" : ""), lbl);
        shBtn.type = "button";
        shBtn.addEventListener("click", () => {
          closeSellerMenuSheet();
          switchSellerTab(item.id);
        });
        sSheet.appendChild(shBtn);
      }
    });

    const inMoreMenu = SELLER_NAV_ITEMS.slice(3).some((it) => it.id === state.sellerTab);
    const menuBtn = el("button", "mobile-nav-btn" + (inMoreMenu ? " is-active" : ""), lang === "ru" ? "Меню" : "Menu");
    menuBtn.type = "button";
    menuBtn.addEventListener("click", openSellerMenuSheet);
    sMob.appendChild(menuBtn);
  }

  function switchBuyerTab(tabId) {
    state.buyerTab = tabId;
    document.querySelectorAll("#buyer-shell .tab-panel").forEach((p) => p.classList.toggle("is-active", p.id === "panel-" + tabId));
    renderNavs();
  }

  function switchSellerTab(tabId) {
    state.sellerTab = tabId;
    document.querySelectorAll("#seller-shell .tab-panel").forEach((p) => p.classList.toggle("is-active", p.id === "panel-" + tabId));
    renderNavs();
  }

  function enterRole(role) {
    state.role = role;
    saveVisitRole(role);
    document.getElementById("role-gateway").classList.add("is-hidden");
    document.getElementById("buyer-shell").classList.toggle("is-hidden", role !== "buyer");
    document.getElementById("seller-shell").classList.toggle("is-hidden", role !== "seller");
    if (role === "buyer") switchBuyerTab(state.buyerTab || "buyer-home");
    else {
      switchSellerTab(state.sellerTab || "seller-overview");
      loadSellerCloudData();
    }
  }

  function openRoleGateway() {
    closeBuyerAccountSheet();
    closeSellerMenuSheet();
    state.role = null;
    saveVisitRole(null);
    document.getElementById("buyer-shell").classList.add("is-hidden");
    document.getElementById("seller-shell").classList.add("is-hidden");
    document.getElementById("role-gateway").classList.remove("is-hidden");
    lockAuthGate();
  }

  function extractSharedTargetFromSearch(searchStr) {
    if (!searchStr) return null;
    try {
      const params = new URLSearchParams(searchStr);
      const rawUrl = (params.get("url") || "").trim();
      if (rawUrl) return rawUrl;
      const rawText = (params.get("text") || "").trim();
      if (!rawText) return null;
      const urlMatch = rawText.match(/https?:\/\/[^\s]+/i);
      if (urlMatch) return urlMatch[0];
      const handleMatch = rawText.match(/@[A-Za-z0-9_.]{2,}/);
      if (handleMatch) return handleMatch[0];
      const domainMatch = rawText.match(/[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);
      if (domainMatch) return domainMatch[0];
      return rawText;
    } catch (_) {
      return null;
    }
  }

  function applyTranslations() {
    const dict = UI_TEXT[state.lang];
    document.documentElement.lang = state.lang;
    document.title = dict.pageTitle;
    document.querySelectorAll("[data-i18n]").forEach((node) => {
      const k = node.getAttribute("data-i18n");
      if (dict[k]) node.textContent = dict[k];
    });
    document.querySelectorAll(".lang-btn").forEach((btn) => btn.classList.toggle("is-active", btn.getAttribute("data-lang") === state.lang));

    const bPts = document.getElementById("gw-buyer-points");
    const sPts = document.getElementById("gw-seller-points");
    clearNode(bPts);
    clearNode(sPts);
    const pts =
      state.lang === "ru"
        ? { b: ["Реальная проверка WB / Telegram / DNS / RDAP", "AI-разбор скриншота и переписки + OpenPhish", "Общая база жалоб и 6-категорийный гайд"], s: ["Обзор безопасности: KPI + графики + заказы в сом", "Проверка вручную: риски продавца и покупателя", "7 правил защиты, живой Webhook / API и IP Guard"] }
        : { b: ["Live WB, Telegram, DNS & RDAP inspection", "AI screenshot/chat check + OpenPhish feed", "Shared scam reports & 6-category guide"], s: ["Security Overview: KPIs, charts & KGS orders", "Manual Review: seller & buyer risk cards", "7 rules, live Webhook / API & IP Guard"] };
    pts.b.forEach((p) => bPts.appendChild(el("li", "", p)));
    pts.s.forEach((p) => sPts.appendChild(el("li", "", p)));

    const txCat = document.getElementById("tx-category");
    clearNode(txCat);
    TX_CATEGORIES.forEach((c) => {
      const o = document.createElement("option");
      o.value = c.value;
      o.textContent = state.lang === "ru" ? c.ru : c.en;
      txCat.appendChild(o);
    });

    renderNavs();
    renderBuyerPlatforms();
    renderBuyerHomeBlocks();
    renderGuideAndBlog();
    renderBuyerHistory();
    renderBuyerReport();
    renderSellerOverview();
    renderSellerTransactions();
    renderSellerManual();
    renderSellerRules();
    renderSellerAnalytics();
    renderTrustedIps();
    renderArchAndTeam();
    updateSellerAuthUi();
  }

  async function handleCommunityVote(feedback) {
    if (!state.currentReport) return;
    const rep = state.currentReport;
    const key = rep.normalized;
    try {
      const resp = await fetch(`${getApiBase()}/public/report`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          target_input: rep.targetInput,
          normalized_seller: key,
          feedback,
        }),
      });
      if (resp.ok) {
        const data = await resp.json();
        state.complaints[key] = data.community_complaints;
        saveJson(COMPLAINTS_KEY, state.complaints);
        await runLiveBuyerCheck(false, rep.targetInput);
        return;
      }
    } catch (_) {}

    if (feedback === "REPORT_SCAM") {
      state.complaints[key] = Number(state.complaints[key] || 0) + 1;
    } else {
      state.complaints[key] = Math.max(0, Number(state.complaints[key] || 0) - 1);
    }
    saveJson(COMPLAINTS_KEY, state.complaints);
    state.currentReport = scoreDualUrlInBrowser(rep.inspected, null, state.complaints[key]);
    renderBuyerReport();
  }

  function bindScreenshotInput(inputId, nameId, clearId) {
    const inp = document.getElementById(inputId);
    const nameEl = document.getElementById(nameId);
    const clrBtn = document.getElementById(clearId);
    if (!inp) return;
    inp.addEventListener("change", async (e) => {
      const file = e.target.files && e.target.files[0];
      if (!file) return;
      try {
        const compressed = await compressImageToBase64(file, 768, 0.72);
        state.pendingScreenshot = compressed;
        ["bc-screenshot-name", "br-screenshot-name"].forEach((id) => {
          const n = document.getElementById(id);
          if (n) n.textContent = compressed.name;
        });
        ["bc-clear-screenshot", "br-clear-screenshot"].forEach((id) => {
          const b = document.getElementById(id);
          if (b) b.classList.remove("is-hidden");
        });
      } catch (_) {
        if (nameEl) nameEl.textContent = "Image error";
      }
    });
    if (clrBtn) {
      clrBtn.addEventListener("click", () => {
        state.pendingScreenshot = null;
        ["bc-screenshot-input", "br-screenshot-input"].forEach((id) => {
          const i = document.getElementById(id);
          if (i) i.value = "";
        });
        ["bc-screenshot-name", "br-screenshot-name"].forEach((id) => {
          const n = document.getElementById(id);
          if (n) n.textContent = "";
        });
        ["bc-clear-screenshot", "br-clear-screenshot"].forEach((id) => {
          const b = document.getElementById(id);
          if (b) b.classList.add("is-hidden");
        });
      });
    }
  }

  function init() {
    mountStaticIcons();
    refreshVisitorIp();

    document.querySelectorAll(".lang-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.lang = btn.getAttribute("data-lang") === "en" ? "en" : "ru";
        saveLang(state.lang);
        applyTranslations();
      });
    });

    document.getElementById("btn-enter-buyer").addEventListener("click", () => enterRole("buyer"));
    document.getElementById("btn-enter-seller").addEventListener("click", () => enterRole("seller"));
    document.querySelectorAll(".js-switch-role").forEach((b) => b.addEventListener("click", openRoleGateway));
    document.getElementById("buyer-brand-btn").addEventListener("click", () => switchBuyerTab("buyer-home"));

    ["bc-seller-price", "bc-market-price", "bc-age", "bc-reviews", "bc-rating", "bc-email", "bc-prepay", "bc-no-pickup", "bc-personal-card", "bc-stock-photos"].forEach((id) => {
      document.getElementById(id).addEventListener("change", () => {
        state.manualDetailsEdited = true;
      });
    });

    document.getElementById("bc-toggle-details").addEventListener("click", () => {
      state.detailsOpen = !state.detailsOpen;
      document.getElementById("bc-deal-details").classList.toggle("is-hidden", !state.detailsOpen);
    });
    document.getElementById("bc-toggle-evidence").addEventListener("click", () => {
      state.evidenceOpen = !state.evidenceOpen;
      document.getElementById("bc-evidence-panel").classList.toggle("is-hidden", !state.evidenceOpen);
    });
    bindScreenshotInput("bc-screenshot-input", "bc-screenshot-name", "bc-clear-screenshot");
    bindScreenshotInput("br-screenshot-input", "br-screenshot-name", "br-clear-screenshot");

    document.getElementById("buyer-check-form").addEventListener("submit", async (e) => {
      e.preventDefault();
      const report = await runLiveBuyerCheck(true);
      if (report) switchBuyerTab("buyer-result");
    });

    document.getElementById("br-recheck-evidence-btn").addEventListener("click", async () => {
      if (!state.currentReport) return;
      const text = (document.getElementById("br-evidence-text").value || "").trim();
      await runLiveBuyerCheck(true, state.currentReport.targetInput, {
        text,
        screenshot: state.pendingScreenshot,
      });
    });

    document.getElementById("btn-read-tips").addEventListener("click", () => switchBuyerTab("buyer-tips"));
    document.getElementById("btn-try-pro").addEventListener("click", () => enterRole("seller"));
    document.getElementById("btn-back-buyer-home").addEventListener("click", () => switchBuyerTab("buyer-home"));

    document.querySelectorAll("[data-result-tab]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const t = btn.getAttribute("data-result-tab");
        document.querySelectorAll("[data-result-tab]").forEach((b) => b.classList.toggle("is-active", b.getAttribute("data-result-tab") === t));
        document.querySelectorAll(".subtab-pane").forEach((p) => p.classList.toggle("is-active", p.id === "br-pane-" + t));
      });
    });

    document.getElementById("btn-report-scam").addEventListener("click", () => handleCommunityVote("REPORT_SCAM"));
    document.getElementById("btn-confirm-trust").addEventListener("click", () => handleCommunityVote("CONFIRM_SAFE"));
    document.getElementById("btn-clear-buyer-history").addEventListener("click", () => {
      state.history = [];
      saveJson(HISTORY_KEY, []);
      renderBuyerHistory();
    });
    document.getElementById("guide-reset-btn").addEventListener("click", () => {
      delete state.checklist[state.activeGuideCat];
      saveJson(CHECKLIST_KEY, state.checklist);
      renderGuideAndBlog();
    });

    document.getElementById("btn-see-all-tx").addEventListener("click", () => switchSellerTab("seller-transactions"));
    document.getElementById("btn-back-to-tx").addEventListener("click", () => switchSellerTab("seller-transactions"));

    document.getElementById("st-search").addEventListener("input", (e) => { state.txSearch = e.target.value; state.txPage = 1; renderSellerTransactions(); });
    document.getElementById("st-period").addEventListener("change", (e) => { state.txPeriod = e.target.value; state.txPage = 1; renderSellerTransactions(); });
    document.getElementById("st-amount-filter").addEventListener("change", (e) => { state.txAmountFilter = e.target.value; state.txPage = 1; renderSellerTransactions(); });
    document.getElementById("st-risk-filter").addEventListener("change", (e) => { state.txRiskFilter = e.target.value; state.txPage = 1; renderSellerTransactions(); });
    document.getElementById("st-reset-btn").addEventListener("click", () => {
      state.txFilter = "ALL"; state.txSearch = ""; state.txPeriod = "all"; state.txAmountFilter = "all"; state.txRiskFilter = "all";
      document.getElementById("st-search").value = ""; document.getElementById("st-period").value = "all"; document.getElementById("st-amount-filter").value = "all"; document.getElementById("st-risk-filter").value = "all";
      renderSellerTransactions();
    });
    document.getElementById("st-prev-btn").addEventListener("click", () => { if (state.txPage > 1) { state.txPage -= 1; renderSellerTransactions(); } });
    document.getElementById("st-next-btn").addEventListener("click", () => { state.txPage += 1; renderSellerTransactions(); });

    document.getElementById("sm-btn-approve").addEventListener("click", () => applyManualDecision("APPROVE"));
    document.getElementById("sm-btn-block").addEventListener("click", () => applyManualDecision("BLOCK"));
    document.getElementById("sm-btn-review").addEventListener("click", () => applyManualDecision("REVIEW"));

    document.getElementById("sr-check-all").addEventListener("change", (e) => { state.sellerSettings.checkAll = e.target.checked; });
    document.getElementById("sr-auto-block").addEventListener("change", (e) => { state.sellerSettings.autoBlock = e.target.checked; });
    document.getElementById("sr-medium-review").addEventListener("change", (e) => { state.sellerSettings.mediumReview = e.target.checked; });
    document.getElementById("sr-block-threshold").addEventListener("change", (e) => { state.sellerSettings.blockThreshold = Number(e.target.value) || 80; });
    document.getElementById("sr-save-settings-btn").addEventListener("click", saveSellerCloudSettings);

    document.getElementById("si-toggle-provider").addEventListener("click", () => {
      state.sellerSettings.providerConnected = !state.sellerSettings.providerConnected;
      renderSellerIntegrations();
      saveSellerCloudSettings();
    });
    document.getElementById("si-save-webhook-btn").addEventListener("click", saveSellerCloudSettings);
    document.getElementById("si-test-webhook-btn").addEventListener("click", testSellerWebhook);
    document.getElementById("si-rotate-key-btn").addEventListener("click", rotateSellerApiKey);
    document.getElementById("si-copy-key-btn").addEventListener("click", () => {
      const val = document.getElementById("si-api-key").value;
      if (navigator.clipboard && val) navigator.clipboard.writeText(val).catch(() => {});
    });

    document.getElementById("backend-toggle").addEventListener("change", async (e) => {
      const pill = document.getElementById("backend-status");
      state.useLocalBackend = e.target.checked;
      renderSellerIntegrations();
      if (!e.target.checked) {
        state.backendConnected = false;
        pill.textContent = "Render Cloud API";
        pill.className = "status-pill mono is-online";
        refreshVisitorIp();
        return;
      }
      try {
        const ctrl = new AbortController();
        setTimeout(() => ctrl.abort(), 2000);
        const r = await fetch(`${LOCAL_API_BASE}/network/ip`, { signal: ctrl.signal });
        const d = await r.json();
        state.backendConnected = true;
        pill.textContent = `Local (${d.ip})`;
        pill.className = "status-pill mono is-online";
        refreshVisitorIp();
      } catch (_) {
        state.backendConnected = false;
        state.useLocalBackend = false;
        e.target.checked = false;
        renderSellerIntegrations();
        pill.textContent = "Local offline · Render active";
        pill.className = "status-pill mono is-error";
      }
    });

    document.getElementById("btn-open-seller-auth").addEventListener("click", () => openSellerAuthModal("login"));
    document.getElementById("btn-seller-logout").addEventListener("click", logoutSellerCloud);
    document.getElementById("seller-auth-close").addEventListener("click", () => document.getElementById("seller-auth-modal").classList.add("is-hidden"));
    document.querySelectorAll("[data-sauth-tab]").forEach((btn) => {
      btn.addEventListener("click", () => openSellerAuthModal(btn.getAttribute("data-sauth-tab")));
    });
    document.getElementById("seller-auth-form").addEventListener("submit", submitSellerAuthForm);
    document.getElementById("sauth-ip-verify-btn").addEventListener("click", verifySellerIpStep);

    document.getElementById("sa-export-btn").addEventListener("click", () => {
      const csv = "\uFEFFtime,module,action,details\r\n" + state.auditLogs.map((l) => `${l.time},${l.module},${l.action},"${l.details.replace(/"/g, '""')}"`).join("\r\n");
      const blob = new Blob([csv], { type: "text/csv;charset=utf-8;" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "veriflow_audit.csv";
      a.click();
      URL.revokeObjectURL(url);
    });

    document.querySelectorAll(".js-open-sim-modal").forEach((b) => b.addEventListener("click", () => document.getElementById("sim-modal").classList.remove("is-hidden")));
    document.getElementById("sim-modal-close").addEventListener("click", () => document.getElementById("sim-modal").classList.add("is-hidden"));
    document.getElementById("tx-scorer-form").addEventListener("submit", (e) => { e.preventDefault(); submitSimOrder(); });

    document.getElementById("btn-open-support-modal").addEventListener("click", () => document.getElementById("support-modal").classList.remove("is-hidden"));
    document.getElementById("support-modal-close").addEventListener("click", () => document.getElementById("support-modal").classList.add("is-hidden"));

    document.getElementById("ipg-check-btn").addEventListener("click", simulateIpGuardLogin);
    document.getElementById("ipg-verify-btn").addEventListener("click", verifyIpChallenge);

    document.getElementById("buyer-mobile-account-btn").addEventListener("click", openBuyerAccountSheet);
    document.getElementById("buyer-sheet-close").addEventListener("click", closeBuyerAccountSheet);
    document.getElementById("buyer-account-sheet").addEventListener("click", (e) => {
      if (e.target.id === "buyer-account-sheet") closeBuyerAccountSheet();
    });
    document.getElementById("seller-sheet-close").addEventListener("click", closeSellerMenuSheet);
    document.getElementById("seller-menu-sheet").addEventListener("click", (e) => {
      if (e.target.id === "seller-menu-sheet") closeSellerMenuSheet();
    });
    document.getElementById("seller-sheet-support").addEventListener("click", () => {
      closeSellerMenuSheet();
      document.getElementById("support-modal").classList.remove("is-hidden");
    });

    applyTranslations();

    const sharedTarget = extractSharedTargetFromSearch(window.location.search);
    if (sharedTarget) {
      state.manualDetailsEdited = false;
      document.getElementById("bc-target").value = sharedTarget;
      try { window.history.replaceState({}, "", window.location.pathname); } catch (_) {}
      enterRole("buyer");
      switchBuyerTab("buyer-result");
      runLiveBuyerCheck(true);
    } else if (state.role) {
      enterRole(state.role);
    } else {
      openRoleGateway();
    }
  }

  document.addEventListener("DOMContentLoaded", init);
})();
