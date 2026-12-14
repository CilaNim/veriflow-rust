(function () {
  "use strict";

  const LANG_KEY = "veriflow_docs_lang";
  const ROLE_SESSION_KEY = "veriflow_docs_visit_role";
  const CHECKLIST_KEY = "veriflow_docs_checklist";
  const HISTORY_KEY = "veriflow_docs_buyer_history";
  const COMPLAINTS_KEY = "veriflow_docs_complaints";

  const state = {
    lang: loadLang(),
    role: loadVisitRole(), // null on every new tab/visit -> shows RoleGateway
    activeTab: "buyer-home",
    platform: "instagram",
    detailsOpen: true,
    activeResultTab: "overview",
    activeGuideCat: "marketplaces",
    checklist: loadJson(CHECKLIST_KEY, {}),
    history: loadJson(HISTORY_KEY, []),
    complaints: loadJson(COMPLAINTS_KEY, {
      "tech_discount_kg": 3,
      "apple-iphone-sale.xyz": 5,
      "xn--steam-kys-e1a.top": 2,
    }),
    currentReport: null,
    backendConnected: false,
    backendIp: null,
    trustedIps: ["194.152.38.14", "172.58.12.44"],
    activeChallenge: null,
  };

  function loadLang() {
    try {
      return localStorage.getItem(LANG_KEY) === "en" ? "en" : "ru";
    } catch (_) {
      return "ru";
    }
  }

  function saveLang(lang) {
    try {
      localStorage.setItem(LANG_KEY, lang);
    } catch (_) {}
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
      if (role) {
        sessionStorage.setItem(ROLE_SESSION_KEY, role);
      } else {
        sessionStorage.removeItem(ROLE_SESSION_KEY);
      }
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
    try {
      localStorage.setItem(key, JSON.stringify(val));
    } catch (_) {}
  }

  function el(tag, className, text) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined && text !== null) node.textContent = String(text);
    return node;
  }

  function clearNode(node) {
    while (node.firstChild) node.removeChild(node.firstChild);
  }

  const UI_TEXT = {
    ru: {
      pageTitle: "VeriFlow AntiFraud — Проверка продавцов и антифрод-система",
      gwBrandSub: "Двухролевая система безопасности",
      gwPill: "Двойная защита сделок",
      gwTitle: "Выберите режим работы в VeriFlow",
      gwSubtitle: "Защита покупателей от недобросовестных продавцов и ML-мониторинг платежей для бизнеса в одном решении.",
      gwBuyerKicker: "ДЛЯ ПОКУПАТЕЛЕЙ",
      gwBuyerTitle: "Я Покупатель",
      gwBuyerDesc: "Проверяйте продавцов в Instagram, Telegram и на маркетплейсах до перевода денег. Индекс доверия 0–100, анализ цены, возраста аккаунта и жалоб сообщества.",
      gwBuyerBtn: "Войти как Покупатель →",
      gwSellerKicker: "ДЛЯ БИЗНЕСА И КОМАНД",
      gwSellerTitle: "Я Продавец / Бизнес",
      gwSellerDesc: "Гибридный антифрод-скоринг транзакций (ML + 7 правил), защита от перебора карт, настройка порогов и подтверждение новых IP-адресов (IP Guard).",
      gwSellerBtn: "Войти как Продавец →",
      switchRoleBtn: "Сменить роль",

      bhBadge: "Проверка продавцов перед покупкой",
      bhTitle: "Узнай, можно ли доверять продавцу перед покупкой",
      bhSubtitle: "Вставьте ссылку на сайт, Instagram/Telegram-профиль или никнейм магазина. Движок оценит цену, возраст, реквизиты и жалобы покупателей за доли секунды.",
      bhCheckBtn: "Проверить →",
      bhPresetsLabel: "Быстрые сценарии",
      bhToggleDetails: "Параметры сделки ▾",
      bcSellerPrice: "Цена продавца",
      bcMarketPrice: "Рыночная цена",
      bcCurrency: "Валюта",
      bcAge: "Возраст аккаунта/сайта (дн.)",
      bcReviews: "Количество отзывов",
      bcRating: "Рейтинг (0–5)",
      bcEmail: "Контактный email продавца (если есть)",
      bcPrepay: "Требует 100% предоплату",
      bcNoPickup: "Отказ от самовывоза / осмотра",
      bcPersonalCard: "Перевод на личную карту (P2P)",
      bcStockPhotos: "Подозрение на стоковые фото",
      bhStatChecks: "проверок магазинов и аккаунтов",
      bhStatAccuracy: "точность выявления скам-витрин",
      bhStatSpeed: "скоринг на гибридном движке",
      bhHowTitle: "Как работает проверка",
      bhSafetyTitle: "Безопасность до первого перевода",
      bhSafetyDesc: "VeriFlow не запрашивает реквизиты вашей карты. Мы анализируем только публичные параметры продавца и условия сделки.",
      bhSafetyBtn: "Открыть гайд по категориям →",

      brTitle: "Отчёт о надёжности продавца",
      brNewCheck: "← Новая проверка",
      brTrustLabel: "Индекс доверия",
      brDiscountKpi: "Отклонение цены",
      brComplaintsKpi: "Жалобы базы",
      brTabOverview: "Обзор",
      brTabDetails: "Детали анализа",
      brTabRecs: "Рекомендации",
      brFeedbackHint: "Помогите другим покупателям: обновите статус этого продавца в локальной базе жалоб.",
      brReportScam: "Сообщить об обмане",
      brConfirmTrust: "Подтвердить надёжность",

      guideTitle: "Гайд по проверке категорий магазинов",
      guideSubtitle: "Признаки надёжности, красные флаги, интерактивный чек-лист и связь с правилами VeriFlow.",
      guideSafeTitle: "Признаки надёжного магазина",
      guideRedTitle: "Красные флаги",
      guideChecklistTitle: "Интерактивный чек-лист перед оплатой",
      guideResetBtn: "Сбросить",
      guideRulesTitle: "Связанные правила VeriFlow",
      guideRulesDesc: "Какие правила срабатывают при риске в этой категории.",

      bhHistTitle: "История проверок",
      bhHistSubtitle: "Сохранённые отчёты по продавцам в текущей сессии и жалобы сообщества.",
      bhHistClear: "Очистить историю",
      bhHistEmpty: "История проверок пока пуста. Запустите проверку продавца во вкладке «Проверка».",

      blogTitle: "База знаний о безопасности покупок",
      blogSubtitle: "Практические разборы схем обмана в соцсетях, P2P и на маркетплейсах.",
      blogProTitle: "Для команд и маркетплейсов",
      blogProDesc: "Переключитесь в режим Продавца, чтобы протестировать 8-признаковый ML-ансамбль и API-интеграцию с Rust-бэкендом.",
      blogProBtn: "Перейти в Seller Mode →",

      scorerTitle: "Симулятор антифрод-скоринга (Seller Mode)",
      scorerSubtitle: "Клиентская копия 8 ML-признаков и 7 правил VeriFlow с реальным замером времени.",
      scorerBackendToggle: "Локальный Rust API (127.0.0.1:8000)",
      scorerPresetsLabel: "Сценарии транзакций",
      txAmount: "Сумма",
      txCurrency: "Валюта",
      txCategory: "Категория мерчанта",
      txEmail: "Email покупателя",
      txCardCountry: "Страна карты",
      txIpAddress: "IP-адрес",
      txIpCountry: "Страна IP",
      txUseMyIp: "Подставить мой IP",
      txAccountAge: "Возраст аккаунта (дн.)",
      txHour: "Час операции (0-23)",
      txVelocity: "Частота (10 мин)",
      txNewDevice: "Новое устройство (is_new_device)",
      txSubmitBtn: "Рассчитать риск-скор",
      txResultTitle: "Вердикт гибридного движка",
      txKpiFinal: "Итоговый риск",
      txKpiLatency: "Задержка",
      txFactorsTitle: "Факторы решения (ML + Rules)",
      txNoFactors: "Выраженных риск-факторов не выявлено.",

      ipgTitle: "Демонстрация IP Guard (Защита аккаунта)",
      ipgSubtitle: "Симуляция входа с доверенного и незнакомого IP-адреса с 6-значным подтверждением и управлением списком доверенных IP.",
      ipgSimTitle: "Проверка IP при входе",
      ipgIpLabel: "IP-адрес входа",
      ipgCountryLabel: "Страна",
      ipgPresetTrusted: "Доверенный IP (офис)",
      ipgPresetUnknown: "Незнакомый IP (DE)",
      ipgRunBtn: "Симулировать вход",
      ipgWarnTitle: "Обнаружен вход с нового IP-адреса",
      ipgVerifyBtn: "Подтвердить IP",
      ipgTrustedTitle: "Доверенные IP-адреса",
      ipgTrustedDesc: "Отозвать доступ можно для любого адреса, кроме последнего активного.",

      archTitle: "Архитектура VeriFlow и команда",
      archSubtitle: "Полный стек на Rust без C-зависимостей: Axum, Tokio, Rustls, Leptos WASM и Cloud Firestore REST.",
      archRepoBtn: "Открыть репозиторий GitHub",
      archStackTitle: "Технологический стек (100% Rust)",
      archQuickstartTitle: "Локальный запуск",
      archQuickstartDesc: "Клонируйте репозиторий и запустите backend API и WASM-фронтенд.",
      archTeamTitle: "Команда проекта",
    },
    en: {
      pageTitle: "VeriFlow AntiFraud — Seller Verification & Payment Risk Engine",
      gwBrandSub: "Dual-Role Security Platform",
      gwPill: "Two-Sided Transaction Protection",
      gwTitle: "Choose Your VeriFlow Workspace",
      gwSubtitle: "Protect buyers from scam storefronts and power merchant checkout fraud scoring in one Rust-native platform.",
      gwBuyerKicker: "FOR BUYERS",
      gwBuyerTitle: "I am a Buyer",
      gwBuyerDesc: "Verify Instagram, Telegram, and marketplace sellers before paying. Instant 0–100 Trust Score across pricing, tenure, and community scam reports.",
      gwBuyerBtn: "Enter as Buyer →",
      gwSellerKicker: "FOR MERCHANTS & RISK TEAMS",
      gwSellerTitle: "I am a Seller / Merchant",
      gwSellerDesc: "Hybrid checkout fraud scoring (ML + 7 rules), velocity defense, tunable thresholds, and IP Guard verification for unfamiliar login networks.",
      gwSellerBtn: "Enter as Seller →",
      switchRoleBtn: "Switch Role",

      bhBadge: "Pre-purchase seller verification",
      bhTitle: "Check whether a seller is trustworthy before you pay",
      bhSubtitle: "Paste a store URL, Instagram/Telegram handle, or shop name. The engine evaluates price anomaly, account tenure, payout method, and community complaints.",
      bhCheckBtn: "Check Seller →",
      bhPresetsLabel: "Quick Scenarios",
      bhToggleDetails: "Deal Details ▾",
      bcSellerPrice: "Seller Price",
      bcMarketPrice: "Market Price",
      bcCurrency: "Currency",
      bcAge: "Account / Site Age (days)",
      bcReviews: "Review Count",
      bcRating: "Rating (0–5)",
      bcEmail: "Seller Contact Email (optional)",
      bcPrepay: "Requires 100% prepayment",
      bcNoPickup: "Refuses pickup / inspection",
      bcPersonalCard: "Transfer to personal card (P2P)",
      bcStockPhotos: "Stock photos suspected",
      bhStatChecks: "seller & storefront checks",
      bhStatAccuracy: "scam storefront detection rate",
      bhStatSpeed: "hybrid scoring latency",
      bhHowTitle: "How It Works",
      bhSafetyTitle: "Safety Before Your First Transfer",
      bhSafetyDesc: "VeriFlow never asks for your card numbers. We only evaluate public seller signals and deal terms.",
      bhSafetyBtn: "Open Category Guide →",

      brTitle: "Seller Trust Report",
      brNewCheck: "← New Check",
      brTrustLabel: "Trust Score",
      brDiscountKpi: "Price Discount",
      brComplaintsKpi: "Community Reports",
      brTabOverview: "Overview",
      brTabDetails: "Analysis Details",
      brTabRecs: "Recommendations",
      brFeedbackHint: "Help other buyers by updating this seller's status in the local community registry.",
      brReportScam: "Report Scam",
      brConfirmTrust: "Confirm Trustworthy",

      guideTitle: "Store Category Verification Guide",
      guideSubtitle: "Trust signals, red flags, interactive checklist, and VeriFlow rule mapping.",
      guideSafeTitle: "Safe Signs",
      guideRedTitle: "Red Flags",
      guideChecklistTitle: "Pre-Payment Verification Checklist",
      guideResetBtn: "Reset",
      guideRulesTitle: "Mapped VeriFlow Rules",
      guideRulesDesc: "Signals triggered by risk patterns in this vertical.",

      bhHistTitle: "Verification History",
      bhHistSubtitle: "Saved seller reports in this browser and community complaint counts.",
      bhHistClear: "Clear History",
      bhHistEmpty: "No checks recorded yet. Run a seller check from the Check tab.",

      blogTitle: "Buyer Safety Knowledge Base",
      blogSubtitle: "Practical breakdowns of social-commerce, P2P, and marketplace fraud patterns.",
      blogProTitle: "For Risk Teams & Marketplaces",
      blogProDesc: "Switch to Seller Mode to test the 8-feature ML ensemble and local Rust backend API integration.",
      blogProBtn: "Switch to Seller Mode →",

      scorerTitle: "Checkout Risk Simulator (Seller Mode)",
      scorerSubtitle: "Client-side mirror of VeriFlow's 8-feature ML ensemble + 7 rules with real performance.now() timing.",
      scorerBackendToggle: "Local Rust API (127.0.0.1:8000)",
      scorerPresetsLabel: "Transaction Scenarios",
      txAmount: "Amount",
      txCurrency: "Currency",
      txCategory: "Merchant Category",
      txEmail: "Customer Email",
      txCardCountry: "Card Country",
      txIpAddress: "IP Address",
      txIpCountry: "IP Country",
      txUseMyIp: "Use My IP",
      txAccountAge: "Account Age (days)",
      txHour: "Hour (0-23)",
      txVelocity: "Velocity (10m)",
      txNewDevice: "New Device (is_new_device)",
      txSubmitBtn: "Score Transaction",
      txResultTitle: "Hybrid Engine Verdict",
      txKpiFinal: "Final Risk",
      txKpiLatency: "Latency",
      txFactorsTitle: "Decision Factors (ML + Rules)",
      txNoFactors: "No elevated risk factors triggered.",

      ipgTitle: "IP Guard Demo (Account Protection)",
      ipgSubtitle: "Simulate trusted vs unfamiliar IP login with 6-digit challenge verification and trusted IP revocation.",
      ipgSimTitle: "Sign-In IP Verification",
      ipgIpLabel: "Login IP Address",
      ipgCountryLabel: "Country",
      ipgPresetTrusted: "Trusted IP (Office)",
      ipgPresetUnknown: "Unknown IP (DE)",
      ipgRunBtn: "Simulate Login",
      ipgWarnTitle: "Sign-in from unfamiliar IP detected",
      ipgVerifyBtn: "Verify IP",
      ipgTrustedTitle: "Trusted IP Addresses",
      ipgTrustedDesc: "Revoke any trusted IP except the last remaining address.",

      archTitle: "VeriFlow Architecture & Team",
      archSubtitle: "Zero-C-deps 100% Rust stack: Axum, Tokio, Rustls, Leptos WASM, and Cloud Firestore REST.",
      archRepoBtn: "Open GitHub Repository",
      archStackTitle: "Technology Stack (100% Rust)",
      archQuickstartTitle: "Local Quickstart",
      archQuickstartDesc: "Clone the repository and start the backend API and WASM frontend.",
      archTeamTitle: "Project Team",
    },
  };

  const GATEWAY_POINTS = {
    ru: {
      buyer: [
        "Индекс доверия 0–100 (SAFE / CAUTION / SCAM)",
        "Проверка скидок, возраста аккаунта и P2P-рисков",
        "Жалобы сообщества и 6-категорийный гайд безопасности",
      ],
      seller: [
        "Гибридный скоринг (24 Decision Stumps + Logistic Regression)",
        "7 правил, velocity-защита и настройка порогов",
        "IP Guard: 6-значное подтверждение новых IP-адресов",
      ],
    },
    en: {
      buyer: [
        "0–100 Trust Score (SAFE / CAUTION / SCAM)",
        "Price anomaly, account age & P2P transfer analysis",
        "Community scam reports & 6-category safety guide",
      ],
      seller: [
        "Hybrid scoring (24 Decision Stumps + Logistic Regression)",
        "7 rules, velocity defense & configurable thresholds",
        "IP Guard: 6-digit verification for unfamiliar login IPs",
      ],
    },
  };

  const NAV_BY_ROLE = {
    buyer: [
      { id: "buyer-home", ru: "Проверка", en: "Check" },
      { id: "buyer-result", ru: "Отчёт", en: "Report" },
      { id: "buyer-guide", ru: "Гайд", en: "Guide" },
      { id: "buyer-history", ru: "История", en: "History" },
      { id: "buyer-blog", ru: "Блог", en: "Blog" },
      { id: "arch", ru: "О проекте", en: "About" },
    ],
    seller: [
      { id: "seller-scorer", ru: "Симулятор", en: "Simulator" },
      { id: "seller-ipguard", ru: "Безопасность IP", en: "IP Guard" },
      { id: "arch", ru: "Архитектура", en: "Architecture" },
    ],
  };

  /* ================= BUYER MODE ENGINE ================= */
  const BUYER_PRESETS = [
    {
      id: "safe_official",
      ru: "1. Надёжный магазин",
      en: "1. Trusted Store",
      platform: "ozon",
      data: {
        target: "https://www.ozon.ru/seller/official-electronics",
        sellerPrice: "980",
        marketPrice: "1020",
        currency: "USD",
        age: "940",
        reviews: "412",
        rating: "4.9",
        email: "support@ozon.ru",
        prepay: false,
        noPickup: false,
        personalCard: false,
        stockPhotos: false,
      },
    },
    {
      id: "scam_insta",
      ru: "2. Скам iPhone в Instagram (-62%)",
      en: "2. Scam Instagram iPhone (-62%)",
      platform: "instagram",
      data: {
        target: "@tech_discount_kg",
        sellerPrice: "420",
        marketPrice: "1100",
        currency: "USD",
        age: "12",
        reviews: "2",
        rating: "3.1",
        email: "sales@tempmail.com",
        prepay: true,
        noPickup: true,
        personalCard: true,
        stockPhotos: true,
      },
    },
    {
      id: "caution_tg",
      ru: "3. Сомнительный Telegram-канал",
      en: "3. Caution Telegram Shop",
      platform: "telegram",
      data: {
        target: "@sneakers_outlet_bishkek",
        sellerPrice: "95",
        marketPrice: "155",
        currency: "USD",
        age: "45",
        reviews: "8",
        rating: "4.1",
        email: "sneakers.outlet@gmail.com",
        prepay: true,
        noPickup: false,
        personalCard: true,
        stockPhotos: false,
      },
    },
    {
      id: "phish_clone",
      ru: "4. Фишинг-клон маркетплейса",
      en: "4. Marketplace Phishing Clone",
      platform: "wildberries",
      data: {
        target: "http://w1ldberries-pay.xyz",
        sellerPrice: "180",
        marketPrice: "490",
        currency: "USD",
        age: "4",
        reviews: "0",
        rating: "0.0",
        email: "pay@guerrillamail.com",
        prepay: true,
        noPickup: true,
        personalCard: true,
        stockPhotos: true,
      },
    },
  ];

  const RISKY_TLDS = ["xyz", "top", "shop", "click", "icu", "cfd", "tk", "ml"];
  const DISPOSABLE_DOMAINS = [
    "tempmail.com",
    "10minutemail.com",
    "guerrillamail.com",
    "mailinator.com",
    "yopmail.com",
    "trashmail.com",
    "throwaway.email",
    "dispostable.com",
    "sharklasers.com",
    "getnada.com",
  ];

  function normalizeSellerTarget(raw) {
    let s = (raw || "").trim().toLowerCase();
    s = s.replace(/^https?:\/\//, "").replace(/^www\./, "").replace(/^@/, "");
    s = s.split("?")[0].split("#")[0].replace(/\/+$/, "");
    return s;
  }

  function hasSuspiciousTargetPattern(raw) {
    const lower = (raw || "").trim().toLowerCase();
    const host = normalizeSellerTarget(raw).split("/")[0];
    const isRawIp = /^\d{1,3}(\.\d{1,3}){3}$/.test(host);
    const isPunycode = host.includes("xn--");
    const tld = host.includes(".") ? host.split(".").pop() : "";
    const isRiskyTld = RISKY_TLDS.includes(tld);
    const typosquat =
      host.includes("w1ldberries") ||
      host.includes("oz0n") ||
      host.includes("kaspi-pay") ||
      host.includes("app1e") ||
      host.includes("al1express") ||
      (host.includes("wildberries") && !host.endsWith("wildberries.ru") && !host.endsWith("wildberries.kz"));
    return {
      isHttp: /^http:\/\//.test(lower),
      isRawIp,
      isPunycode,
      isRiskyTld,
      tld,
      typosquat,
      anySuspicious: isRawIp || isPunycode || isRiskyTld || typosquat,
    };
  }

  function isDisposableEmail(email) {
    const idx = email.indexOf("@");
    if (idx === -1) return false;
    return DISPOSABLE_DOMAINS.includes(email.slice(idx + 1).trim().toLowerCase());
  }

  function renderBuyerTargetHints() {
    const box = document.getElementById("bc-target-hints");
    clearNode(box);
    const raw = document.getElementById("bc-target").value;
    const norm = normalizeSellerTarget(raw);
    const pat = hasSuspiciousTargetPattern(raw);
    const lang = state.lang;

    if (!norm) return;
    box.appendChild(el("span", "mini-tag mono", norm));
    if (pat.isHttp) box.appendChild(el("span", "mini-tag mini-tag-danger mono", "HTTP"));
    if (pat.isPunycode) box.appendChild(el("span", "mini-tag mini-tag-danger mono", "xn--"));
    if (pat.isRiskyTld) box.appendChild(el("span", "mini-tag mini-tag-warn mono", "." + pat.tld));
    if (pat.typosquat) {
      box.appendChild(el("span", "mini-tag mini-tag-danger", lang === "ru" ? "Мимикрия бренда" : "Brand Lookalike"));
    }
  }

  function evaluateBuyerCheck(saveToHistory) {
    const start = performance.now();
    const targetInput = document.getElementById("bc-target").value.trim();
    const normalized = normalizeSellerTarget(targetInput);
    const sellerPrice = Math.max(0.01, parseFloat(document.getElementById("bc-seller-price").value) || 1);
    const marketPrice = Math.max(0.01, parseFloat(document.getElementById("bc-market-price").value) || sellerPrice);
    const currency = document.getElementById("bc-currency").value || "USD";
    const age = Math.max(0, parseInt(document.getElementById("bc-age").value, 10) || 0);
    const reviews = Math.max(0, parseInt(document.getElementById("bc-reviews").value, 10) || 0);
    const rating = Math.min(5, Math.max(0, parseFloat(document.getElementById("bc-rating").value) || 0));
    const email = (document.getElementById("bc-email").value || "").trim().toLowerCase();
    const prepay = Boolean(document.getElementById("bc-prepay").checked);
    const noPickup = Boolean(document.getElementById("bc-no-pickup").checked);
    const personalCard = Boolean(document.getElementById("bc-personal-card").checked);
    const stockPhotos = Boolean(document.getElementById("bc-stock-photos").checked);

    const discount = marketPrice > 0 ? Math.max(0, ((marketPrice - sellerPrice) / marketPrice) * 100) : 0;
    const pat = hasSuspiciousTargetPattern(targetInput);
    const complaints = Number(state.complaints[normalized] || 0);
    const dispEmail = isDisposableEmail(email);

    // 7 Buyer Rules matching backend/src/engine/buyer_rules.rs
    const reasons = [];
    let ruleScore = 0;

    if (discount >= 40) {
      const impact = discount >= 60 ? 34 : 22;
      ruleScore += impact;
      reasons.push({
        source: "RULE",
        code: "PRICE_ANOMALY",
        impact,
        titleRu: `Аномальная скидка (-${discount.toFixed(0)}%)`,
        titleEn: `Price Anomaly (-${discount.toFixed(0)}%)`,
        descRu: "Цена значительно ниже рыночной — частый признак фейкового объявления.",
        descEn: "Seller price is steeply below market benchmark, a common scam lure.",
      });
    }
    if (age <= 30) {
      const impact = age <= 7 ? 28 : 20;
      ruleScore += impact;
      reasons.push({
        source: "RULE",
        code: "FRESH_SELLER_ACCOUNT",
        impact,
        titleRu: `Свежий аккаунт / сайт (${age} дн.)`,
        titleEn: `Fresh Seller Account (${age}d)`,
        descRu: "Регистрация младше 30 дней не даёт подтверждённой истории сделок.",
        descEn: "Account or domain under 30 days lacks verifiable transaction history.",
      });
    }
    if (prepay && noPickup) {
      ruleScore += 25;
      reasons.push({
        source: "RULE",
        code: "PREPAYMENT_AND_NO_PICKUP",
        impact: 25,
        titleRu: "100% предоплата + отказ от осмотра",
        titleEn: "Full Prepayment + No Pickup",
        descRu: "Продавец требует полную предоплату и не допускает самовывоз или проверку.",
        descEn: "Demands 100% upfront payment while refusing in-person inspection.",
      });
    } else if (prepay) {
      ruleScore += 10;
      reasons.push({
        source: "RULE",
        code: "PREPAYMENT_ONLY",
        impact: 10,
        titleRu: "Требуется 100% предоплата",
        titleEn: "Full Prepayment Required",
        descRu: "Оплата до отправки повышает риск при отсутствии защиты площадки.",
        descEn: "Upfront payment increases risk outside marketplace escrow.",
      });
    }
    if (personalCard) {
      ruleScore += 20;
      reasons.push({
        source: "RULE",
        code: "PERSONAL_CARD_TRANSFER",
        impact: 20,
        titleRu: "Перевод на личную карту (P2P)",
        titleEn: "Personal Card P2P Transfer",
        descRu: "P2P-переводы физлицам невозможно оспорить через банковский чарджбэк.",
        descEn: "Direct P2P transfers bypass merchant acquiring and forfeit chargeback rights.",
      });
    }
    if (complaints >= 1) {
      const impact = 20 + Math.min(25, complaints * 8);
      ruleScore += impact;
      reasons.push({
        source: "RULE",
        code: "COMMUNITY_COMPLAINTS",
        impact,
        titleRu: `Жалобы покупателей (${complaints})`,
        titleEn: `Community Scam Reports (${complaints})`,
        descRu: "В локальной базе зафиксированы подтверждённые жалобы на этот профиль.",
        descEn: "Community database contains scam reports against this seller.",
      });
    }
    if (reviews < 5 || rating < 3.4) {
      ruleScore += 15;
      reasons.push({
        source: "RULE",
        code: "LOW_OR_EMPTY_REVIEWS",
        impact: 15,
        titleRu: "Мало отзывов или низкий рейтинг",
        titleEn: "Thin Reviews or Low Rating",
        descRu: `Отзывов: ${reviews}, рейтинг: ${rating.toFixed(1)} из 5.`,
        descEn: `Reviews: ${reviews}, rating: ${rating.toFixed(1)} / 5.0.`,
      });
    }
    if (pat.anySuspicious || stockPhotos || dispEmail) {
      ruleScore += 18;
      reasons.push({
        source: "RULE",
        code: "SUSPICIOUS_TARGET_OR_PHOTOS",
        impact: 18,
        titleRu: "Подозрительный домен, фото или email",
        titleEn: "Suspicious Target, Photos, or Email",
        descRu: "Обнаружены признаки мимикрии домена, стоковых фото или временной почты.",
        descEn: "Detected risky TLD/lookalike domain, stock imagery, or disposable email.",
      });
    }
    ruleScore = Math.min(100, ruleScore);

    // Buyer ML ensemble mirror
    const mlParts = [
      { val: discount >= 50 ? 1.45 : discount >= 25 ? 0.55 : -0.4, ru: "ML: Ценовое отклонение от рынка", en: "ML: Market Price Deviation" },
      { val: age <= 14 ? 1.15 : age <= 45 ? 0.35 : -0.5, ru: "ML: Малый срок жизни продавца", en: "ML: Short Seller Tenure" },
      { val: (prepay ? 0.5 : -0.25) + (personalCard ? 0.75 : -0.25) + (noPickup ? 0.65 : -0.15), ru: "ML: Профиль условий оплаты", en: "ML: Checkout Risk Profile" },
      { val: complaints >= 1 ? 1.3 : reviews >= 25 && rating >= 4.5 ? -0.65 : 0.25, ru: "ML: Сигнал репутации и жалоб", en: "ML: Reputation & Reports Signal" },
    ];
    const logit = mlParts.reduce((a, b) => a + b.val, -1.1);
    const mlScore = Math.min(100, Math.max(0, (1 / (1 + Math.exp(-logit))) * 100));

    mlParts
      .filter((p) => p.val > 0.3)
      .sort((a, b) => b.val - a.val)
      .slice(0, 2)
      .forEach((p) => {
        reasons.push({
          source: "ML",
          code: "ML_SIGNAL",
          impact: Number((p.val * 14).toFixed(1)),
          titleRu: p.ru,
          titleEn: p.en,
          descRu: "Вклад ML-ансамбля из 24 решающих пней и логистической регрессии.",
          descEn: "Contribution from 24 boosted decision stumps + logistic regression.",
        });
      });

    let riskScore = Math.min(100, Math.max(0, mlScore * 0.5 + ruleScore * 0.5));
    if (complaints >= 2 || ruleScore >= 70) {
      riskScore = Math.max(riskScore, 70);
    }
    const trustScore = Math.round(Math.min(100, Math.max(0, 100 - riskScore)));
    const verdict = trustScore >= 70 ? "SAFE" : trustScore >= 40 ? "CAUTION" : "SCAM";

    reasons.sort((a, b) => b.impact - a.impact);
    const latencyMs = Math.max(0.05, performance.now() - start);

    const recRu =
      verdict === "SCAM"
        ? [
            "Не переводите деньги на личную карту (P2P) и не вносите предоплату.",
            "Настаивайте на оплате при получении после проверки или через эскроу маркетплейса.",
            "Если продавец прислал внешнюю ссылку на оплату — закройте страницу.",
          ]
        : verdict === "CAUTION"
        ? [
            "Запросите видео-подтверждение наличия товара с датой на листе бумаги.",
            "Проверьте историю переименований профиля и используйте виртуальную карту с лимитом.",
            "Договоритесь о самовывозе или доставке с осмотром до оплаты.",
          ]
        : [
            "Базовые метрики доверия в норме. Оплачивайте через официальный эквайринг с 3-D Secure.",
            "Сохраняйте чек и переписку до фактического получения заказа.",
          ];

    const recEn =
      verdict === "SCAM"
        ? [
            "Do not send P2P transfers to personal cards or pay 100% upfront.",
            "Insist on marketplace escrow or cash-on-delivery after physical inspection.",
            "Close external payment links immediately.",
          ]
        : verdict === "CAUTION"
        ? [
            "Request a live video showing the product with today's date.",
            "Check account rename history and use a capped virtual card.",
            "Prefer in-person pickup or inspect-on-delivery.",
          ]
        : [
            "Baseline trust indicators look healthy. Pay via official 3-D Secure checkout.",
            "Keep order receipts and chat records until delivery is confirmed.",
          ];

    const report = {
      id: "chk_" + Date.now(),
      targetInput,
      normalized,
      platform: state.platform,
      sellerPrice,
      marketPrice,
      currency,
      discount,
      age,
      reviews,
      rating,
      complaints,
      mlScore,
      ruleScore,
      riskScore,
      trustScore,
      verdict,
      reasons,
      recRu,
      recEn,
      latencyMs,
      createdAt: new Date().toISOString().slice(0, 19).replace("T", " "),
    };

    state.currentReport = report;
    if (saveToHistory) {
      state.history = [report, ...state.history.filter((h) => h.id !== report.id)].slice(0, 20);
      saveJson(HISTORY_KEY, state.history);
      renderBuyerHistory();
    }
    renderBuyerReport();
    return report;
  }

  function verdictCssClass(verdict) {
    if (verdict === "SCAM" || verdict === "BLOCK") return "badge-block";
    if (verdict === "CAUTION" || verdict === "REVIEW") return "badge-review";
    return "badge-approve";
  }

  function fillCssClass(verdict) {
    if (verdict === "SCAM" || verdict === "BLOCK") return "fill-block";
    if (verdict === "CAUTION" || verdict === "REVIEW") return "fill-review";
    return "fill-approve";
  }

  function verdictDisplay(verdict, lang) {
    const map = {
      ru: {
        SAFE: "Надёжно · SAFE",
        CAUTION: "Осторожно · CAUTION",
        SCAM: "Опасно · SCAM",
        APPROVE: "Одобрено · APPROVE",
        REVIEW: "Проверка · REVIEW",
        BLOCK: "Блок · BLOCK",
      },
      en: {
        SAFE: "Safe",
        CAUTION: "Caution",
        SCAM: "Scam Risk",
        APPROVE: "Approve",
        REVIEW: "Review",
        BLOCK: "Block",
      },
    };
    return (map[lang] && map[lang][verdict]) || verdict;
  }

  function renderBuyerReport() {
    const rep = state.currentReport;
    if (!rep) return;
    const lang = state.lang;

    document.getElementById("br-target-sub").textContent = `${rep.targetInput} (${rep.normalized})`;
    document.getElementById("br-trust-score").textContent = String(rep.trustScore);
    document.getElementById("br-platform-pill").textContent = rep.platform;
    document.getElementById("br-latency-pill").textContent = `${rep.latencyMs.toFixed(2)} ms`;
    document.getElementById("br-discount-val").textContent = `-${rep.discount.toFixed(0)}%`;
    document.getElementById("br-ml-rule-val").textContent = `${rep.mlScore.toFixed(0)} / ${rep.ruleScore.toFixed(0)}`;
    document.getElementById("br-complaints-val").textContent = String(rep.complaints);

    const badge = document.getElementById("br-verdict-badge");
    badge.textContent = verdictDisplay(rep.verdict, lang);
    badge.className = "badge " + verdictCssClass(rep.verdict);

    const bar = document.getElementById("br-trust-bar");
    bar.style.width = `${rep.trustScore}%`;
    bar.className = "progress-fill " + fillCssClass(rep.verdict);

    // Overview pane
    const ov = document.getElementById("br-overview-summary");
    clearNode(ov);
    const summaryLine =
      lang === "ru"
        ? `Цена продавца: ${rep.sellerPrice} ${rep.currency} при рыночной ${rep.marketPrice} ${rep.currency}. Возраст аккаунта: ${rep.age} дн., отзывов: ${rep.reviews}, рейтинг: ${rep.rating.toFixed(1)}.`
        : `Seller price: ${rep.sellerPrice} ${rep.currency} vs market ${rep.marketPrice} ${rep.currency}. Account age: ${rep.age}d, reviews: ${rep.reviews}, rating: ${rep.rating.toFixed(1)}.`;
    ov.appendChild(el("p", "card-subtitle", summaryLine));

    const topFactors = rep.reasons.slice(0, 3);
    if (topFactors.length === 0) {
      ov.appendChild(
        el(
          "div",
          "empty-box",
          lang === "ru" ? "Критических риск-факторов не выявлено." : "No elevated risk factors detected."
        )
      );
    } else {
      for (const r of topFactors) {
        const card = el("div", "factor-item");
        const head = el("div", "factor-head");
        const left = el("div", "factor-left");
        left.appendChild(el("span", r.source === "ML" ? "source-tag source-tag-ml" : "source-tag", r.source));
        left.appendChild(el("span", "factor-title", lang === "ru" ? r.titleRu : r.titleEn));
        head.appendChild(left);
        head.appendChild(el("span", "factor-impact mono", `+${r.impact}`));
        card.appendChild(head);
        ov.appendChild(card);
      }
    }

    // Details pane
    const det = document.getElementById("br-factors-list");
    clearNode(det);
    if (rep.reasons.length === 0) {
      det.appendChild(
        el(
          "div",
          "empty-box",
          lang === "ru" ? "Сработавших правил и ML-сигналов нет." : "No triggered rules or ML signals."
        )
      );
    } else {
      for (const r of rep.reasons) {
        const card = el("div", "factor-item");
        const head = el("div", "factor-head");
        const left = el("div", "factor-left");
        left.appendChild(el("span", r.source === "ML" ? "source-tag source-tag-ml" : "source-tag", r.source));
        left.appendChild(el("span", "factor-title", lang === "ru" ? r.titleRu : r.titleEn));
        head.appendChild(left);
        head.appendChild(el("span", "factor-impact mono", `+${r.impact}`));
        card.appendChild(head);
        card.appendChild(el("p", "factor-desc", lang === "ru" ? r.descRu : r.descEn));
        det.appendChild(card);
      }
    }

    // Recs pane
    const recsEl = document.getElementById("br-recs-list");
    clearNode(recsEl);
    for (const item of lang === "ru" ? rep.recRu : rep.recEn) {
      recsEl.appendChild(el("li", "", item));
    }
  }

  function renderBuyerHistory() {
    const container = document.getElementById("buyer-history-list");
    clearNode(container);
    const lang = state.lang;
    if (state.history.length === 0) {
      container.appendChild(el("div", "empty-box", UI_TEXT[lang].bhHistEmpty));
      return;
    }
    for (const item of state.history) {
      const row = el("div", "history-row");
      const left = el("div", "stack-sm");
      left.appendChild(el("div", "host-readout mono", item.targetInput));
      left.appendChild(el("div", "card-subtitle mono", `${item.platform} · ${item.createdAt}`));
      const right = el("div", "trust-badge-row");
      right.appendChild(el("span", "mini-tag mono", `${item.trustScore}/100`));
      right.appendChild(el("span", "badge " + verdictCssClass(item.verdict), verdictDisplay(item.verdict, lang)));
      row.appendChild(left);
      row.appendChild(right);
      row.addEventListener("click", () => {
        state.currentReport = item;
        renderBuyerReport();
        switchTab("buyer-result");
      });
      container.appendChild(row);
    }
  }

  /* ================= ADVANTAGES, STEPS, BLOG ================= */
  const ADVANTAGES = [
    { ruTitle: "Оценка за доли секунды", enTitle: "Sub-millisecond Scoring", ruDesc: "Гибридный движок объединяет ML-ансамбль и 7 правил.", enDesc: "Hybrid engine blends ML stumps with 7 deterministic rules." },
    { ruTitle: "Защита от P2P-ловушек", enTitle: "P2P Trap Detection", ruDesc: "Выявляет требования перевода на личные карты без эскроу.", enDesc: "Flags direct personal card transfers lacking buyer protection." },
    { ruTitle: "Сигналы сообщества", enTitle: "Community Complaints", ruDesc: "Повторные жалобы на продавца снижают индекс доверия.", enDesc: "Repeated scam reports escalate risk for the same seller." },
    { ruTitle: "Без передачи карты", enTitle: "Zero Card Exposure", ruDesc: "Проверяются только публичные данные и условия сделки.", enDesc: "Only public seller signals and deal terms are analyzed." },
  ];

  const HOW_STEPS = [
    { num: "01", ruTitle: "Укажите продавца", enTitle: "Enter Seller Target", ruDesc: "Вставьте URL сайта, никнейм Instagram или Telegram-канал.", enDesc: "Paste a storefront URL, Instagram handle, or Telegram shop." },
    { num: "02", ruTitle: "Задайте условия сделки", enTitle: "Add Deal Signals", ruDesc: "Уточните цену, возраст профиля, отзывы и способ оплаты.", enDesc: "Specify price vs market, tenure, reviews, and payment type." },
    { num: "03", ruTitle: "Получите Trust Score", enTitle: "Get Trust Score", ruDesc: "Оцените индекс доверия 0–100 и конкретные рекомендации.", enDesc: "Review the 0–100 Trust Score and actionable buyer steps." },
  ];

  const BLOG_ARTICLES = [
    {
      tag: "INSTAGRAM / TG",
      ruTitle: "Почему скидка 60% на iPhone — почти всегда скам",
      enTitle: "Why 60% Off Flagship Phones Is Almost Always a Scam",
      ruBody: "Мошенники создают витрину за 2 дня, закупают таргет и просят 100% предоплату на карту дропа. Проверяйте возраст аккаунта, историю смен имени и никогда не переводите на карту физлица без осмотра.",
      enBody: "Scam shops spin up in 48 hours, run targeted ads, and demand 100% P2P card prepayment. Inspect account age, rename history, and refuse off-platform transfers.",
    },
    {
      tag: "P2P & ESCROW",
      ruTitle: "Чарджбэк не работает при P2P-переводе",
      enTitle: "Why Card Chargebacks Fail on P2P Transfers",
      ruBody: "Когда вы переводите по номеру карты или телефона частному лицу, банк видит добровольный перевод, а не оплату товара. Всегда используйте официальный эквайринг с 3-D Secure или эскроу площадки.",
      enBody: "Sending money directly to a personal card registers as a voluntary P2P transfer, voiding merchant chargeback rights. Always use official 3-DS checkout or platform escrow.",
    },
    {
      tag: "PHISHING",
      ruTitle: "Как распознать подмену домена (punycode и дефисы)",
      enTitle: "Spotting Lookalike Domains (Punycode & Hyphens)",
      ruBody: "Фишинговые клоны Wildberries, Ozon и Kaspi маскируются под официальные адреса через зоны .xyz/.top или символы xn--. Сверьте точный домен до ввода карты.",
      enBody: "Phishing clones imitate major marketplaces using .xyz/.top TLDs or xn-- punycode characters. Verify the exact hostname before entering card details.",
    },
  ];

  function renderBuyerStaticBlocks() {
    const lang = state.lang;
    const advEl = document.getElementById("bh-advantages");
    clearNode(advEl);
    for (const a of ADVANTAGES) {
      const card = el("div", "adv-card");
      card.appendChild(el("div", "card-title", lang === "ru" ? a.ruTitle : a.enTitle));
      card.appendChild(el("div", "card-subtitle", lang === "ru" ? a.ruDesc : a.enDesc));
      advEl.appendChild(card);
    }

    const stepsEl = document.getElementById("bh-steps");
    clearNode(stepsEl);
    for (const s of HOW_STEPS) {
      const card = el("div", "step-card");
      card.appendChild(el("div", "step-num", s.num));
      card.appendChild(el("div", "card-title", lang === "ru" ? s.ruTitle : s.enTitle));
      card.appendChild(el("div", "card-subtitle", lang === "ru" ? s.ruDesc : s.enDesc));
      stepsEl.appendChild(card);
    }

    const blogEl = document.getElementById("blog-articles-grid");
    clearNode(blogEl);
    for (const art of BLOG_ARTICLES) {
      const card = el("article", "blog-card");
      card.appendChild(el("span", "blog-tag", art.tag));
      card.appendChild(el("h2", "card-title", lang === "ru" ? art.ruTitle : art.enTitle));
      card.appendChild(el("p", "card-subtitle", lang === "ru" ? art.ruBody : art.enBody));
      blogEl.appendChild(card);
    }
  }

  /* ================= 6-CATEGORY GUIDE ================= */
  const GUIDE_DATA = [
    {
      id: "marketplaces",
      tabRu: "Маркетплейсы",
      tabEn: "Marketplaces",
      titleRu: "Маркетплейсы (Wildberries, Ozon, Amazon, AliExpress)",
      titleEn: "Marketplaces (Wildberries, Ozon, Amazon, AliExpress)",
      descRu: "Главная угроза — фишинговые клоны в рекламе и увод оплаты в мессенджеры.",
      descEn: "Primary threats are lookalike phishing ads and off-platform payment links.",
      safeRu: ["Оплата строго внутри официального приложения или точного домена.", "Реальные отзывы с фото покупателей и история продавца.", "Споры защищены эскроу-механизмом площадки."],
      safeEn: ["Checkout strictly inside official app or verified domain.", "Verified buyer photo reviews and seller tenure.", "Disputes covered by marketplace escrow."],
      redRu: ["Увод в WhatsApp/Telegram для «скидки» или оплаты доставки.", "Домен с лишним дефисом, `-pay` или зоной `.xyz`/`.shop`.", "Требование 100% предоплаты на личную карту."],
      redEn: ["Asks to move to WhatsApp/Telegram for an extra discount.", "Hyphenated lookalike URLs or `.xyz`/`.shop` domains.", "Demands 100% P2P card prepayment."],
      checklistRu: ["Проверить точный домен (без `xn--` и опечаток).", "Убедиться, что оплата идёт через шлюз маркетплейса.", "Отклонить любые внешние ссылки на оплату доставки."],
      checklistEn: ["Verify exact domain spelling (no `xn--` or typos).", "Confirm checkout stays inside marketplace gateway.", "Refuse external links for delivery fees."],
      rules: [
        { code: "GEO_MISMATCH", ru: "Фишинговый шлюз часто работает с иностранного IP.", en: "Phishing checkouts often host on foreign IPs." },
        { code: "SUSPICIOUS_TARGET_OR_PHOTOS", ru: "Мимикрия домена бренда выявляется автоматически.", en: "Brand typosquatting patterns are flagged automatically." },
      ],
    },
    {
      id: "electronics",
      tabRu: "Электроника",
      tabEn: "Electronics",
      titleRu: "Интернет-магазины электроники и смартфонов",
      titleEn: "Electronics & Smartphone Retailers",
      descRu: "Высокий чек делает технику частой приманкой однодневных сайтов.",
      descEn: "High ticket sizes make electronics a top target for non-delivery scams.",
      safeRu: ["Домен старше 1 года, указаны ИНН/БИН и адрес шоурума.", "Цена в пределах 5–15% от официального ритейла.", "Оплата с 3-D Secure или после проверки IMEI."],
      safeEn: ["Domain older than 1 year with verifiable company ID.", "Pricing within 5–15% of authorized retail.", "Supports 3-DS acquiring or IMEI inspection."],
      redRu: ["Флагманы со скидкой 50–70% «по акции конфиската».", "Таймер обратного отсчёта и перевод на карту физлица.", "Чужие или закрытые реквизиты юрлица."],
      redEn: ["Flagships discounted 50–70% under 'customs clearance'.", "Countdown timers paired with P2P card instructions.", "Unrelated or dissolved company tax IDs."],
      checklistRu: ["Проверить ИНН/БИН в государственном реестре.", "Пробить возраст домена (опасно < 30 дней).", "Не вносить предоплату за «растаможку»."],
      checklistEn: ["Look up corporate tax ID in public registry.", "Verify domain registration age (< 30d is high risk).", "Never prepay separate customs fees."],
      rules: [
        { code: "PRICE_ANOMALY", ru: "Скидка 40–60%+ от рынка добавляет +22..+34 к риску.", en: "40–60%+ below market discount adds +22..+34 risk." },
        { code: "HIGH_AMOUNT_ANOMALY", ru: "Чеки от $1200+ получают повышенный вес.", en: "Orders >= $1200 trigger amount anomaly." },
      ],
    },
    {
      id: "digital_goods",
      tabRu: "Цифровые товары",
      tabEn: "Digital Goods",
      titleRu: "Цифровые ключи, подписки и игровой донат",
      titleEn: "Digital Keys, Subscriptions & Gaming",
      descRu: "Мгновенная выдача привлекает кардинг и подставные витрины.",
      descEn: "Instant fulfillment attracts card testing and fake key sites.",
      safeRu: ["Статус официального дистрибьютора.", "Ясная политика замены невалидного ключа.", "Чёткое указание региона активации."],
      safeEn: ["Authorized publisher partner status.", "Clear replacement policy for invalid keys.", "Explicit activation region disclosure."],
      redRu: ["Оплата только криптовалютой без возврата.", "Подарочные карты $100 за $25.", "Поддержка только через анонимный бот."],
      redEn: ["Irreversible crypto-only checkout.", "$100 gift cards sold for $25.", "Support limited to anonymous bots."],
      checklistRu: ["Сверить магазин со списком партнёров издателя.", "Использовать виртуальную карту с лимитом.", "Сохранить скриншот региона активации."],
      checklistEn: ["Check publisher authorized reseller list.", "Use a capped virtual card.", "Save region terms screenshots."],
      rules: [
        { code: "VELOCITY_SPIKE", ru: "Серия попыток оплаты за 10 минут блокируется.", en: "Rapid 10-minute payment bursts trigger block." },
        { code: "DISPOSABLE_EMAIL", ru: "Временные почтовые домены повышают риск.", en: "Disposable inbox domains add risk penalty." },
      ],
    },
    {
      id: "social_commerce",
      tabRu: "Instagram / TG",
      tabEn: "Social Commerce",
      titleRu: "Магазины в Instagram, TikTok и Telegram",
      titleEn: "Instagram, TikTok & Telegram Shops",
      descRu: "Отсутствие эскроу переносит риск недоставки на покупателя.",
      descEn: "No native escrow shifts non-delivery risk to the buyer.",
      safeRu: ["Есть сайт с онлайн-кассой и фискальным чеком.", "Живые отметки покупателей, а не скриншоты чатов.", "Возможен самовывоз или осмотр курьером."],
      safeEn: ["Links to official site with fiscal receipts.", "Real tagged buyer posts rather than cropped chats.", "Supports pickup or inspect-on-delivery."],
      redRu: ["Многократная смена старых названий аккаунта.", "Закрытые комментарии и 100% предоплата на карту.", "Давление фразами «бронь 15 минут»."],
      redEn: ["Frequent past username changes.", "Comments disabled + 100% P2P prepayment.", "High-pressure 15-minute urgency."],
      checklistRu: ["Проверить «Информацию об аккаунте» и историю ников.", "Сделать обратный поиск фото товара.", "Отказаться от P2P-предоплаты без осмотра."],
      checklistEn: ["Check account username change history.", "Run reverse image search on product photos.", "Decline P2P prepayment without inspection."],
      rules: [
        { code: "PREPAYMENT_AND_NO_PICKUP", ru: "Предоплата без осмотра добавляет +25 баллов.", en: "Prepayment + no pickup adds +25 risk points." },
        { code: "PERSONAL_CARD_TRANSFER", ru: "Перевод на личную карту добавляет +20 баллов.", en: "Personal card transfer adds +20 risk points." },
      ],
    },
    {
      id: "crypto_p2p",
      tabRu: "Крипто и P2P",
      tabEn: "Crypto & P2P",
      titleRu: "Криптообменники и P2P-площадки",
      titleEn: "Crypto Exchanges & P2P Desks",
      descRu: "Невозвратные переводы и риск треугольного P2P-фрода.",
      descEn: "Irreversible settlement and triangular P2P fraud risk.",
      safeRu: ["Присутствие на проверенных мониторингах.", "ФИО карты в P2P совпадает с верифицированным профилем.", "HTTPS, 2FA и фиксированный курс до заявки."],
      safeEn: ["Listed on established exchange monitors.", "P2P bank name matches KYC profile.", "HTTPS, 2FA, and transparent fee lock."],
      redRu: ["Курс на 5–15% выгоднее рынка («арбитраж»).", "Просьба перевести третьему лицу.", "Работа с прямого IP или через punycode."],
      redEn: ["Rate 5–15% above spot ('arbitrage').", "Asks to pay an unrelated third-party account.", "Direct IP host or punycode URL."],
      checklistRu: ["Держать сделку строго внутри эскроу биржи.", "Сверить ФИО получателя с KYC контрагента.", "Проверить первую сумму минимальным тестом."],
      checklistEn: ["Keep entire order inside exchange escrow.", "Verify recipient name matches KYC profile.", "Start with a minimal test transfer."],
      rules: [
        { code: "NEW_ACCOUNT_HIGH_RISK", ru: "Новые аккаунты в crypto_exchange строго фильтруются.", en: "Fresh accounts in crypto_exchange are flagged." },
        { code: "NIGHT_HIGH_TICKET", ru: "Крупный ночной перевод добавляет риск.", en: "Nighttime high-ticket transfers add penalty." },
      ],
    },
    {
      id: "crossborder_saas",
      tabRu: "Бутики и SaaS",
      tabEn: "Cross-Border & SaaS",
      titleRu: "Зарубежные бутики и SaaS-подписки",
      titleEn: "Cross-Border Boutiques & SaaS",
      descRu: "Контроль автосписаний, валютной конвертации и юрисдикции.",
      descEn: "Watch for hidden recurring billing and cloned storefronts.",
      safeRu: ["Прозрачная отмена подписки в 1–2 клика.", "Указаны адрес компании, VAT и Refund Policy.", "Оплата через Stripe, Adyen, Paddle."],
      safeEn: ["1-click subscription cancellation.", "Published address, VAT, and Refund Policy.", "Powered by Stripe, Adyen, or Paddle."],
      redRu: ["Триал за $1, скрывающий списание $79/мес.", "Шаблон люкс-бренда на свежем домене.", "Несовпадение валюты и страны компании."],
      redEn: ["$1 trial hiding $79/month recurring fee.", "Luxury template cloned onto a 1-week domain.", "Currency and entity country mismatch."],
      checklistRu: ["Привязывать виртуальную карту с лимитом.", "Прочитать Refund Policy до оплаты.", "Проверить условия таможенных сборов."],
      checklistEn: ["Use a capped virtual card for trials.", "Read Refund Policy before authorizing.", "Confirm international duties upfront."],
      rules: [
        { code: "GEO_MISMATCH", ru: "Расхождение страны карты и IP покупателя.", en: "Card country vs shopper IP divergence." },
        { code: "NEW_DEVICE_FOREIGN_IP", ru: "Новое устройство с иностранного IP.", en: "New device on foreign IP network." },
      ],
    },
  ];

  function renderGuideCategories() {
    const container = document.getElementById("guide-categories");
    clearNode(container);
    const lang = state.lang;
    for (const cat of GUIDE_DATA) {
      const btn = el("button", "cat-pill" + (cat.id === state.activeGuideCat ? " is-active" : ""), lang === "ru" ? cat.tabRu : cat.tabEn);
      btn.type = "button";
      btn.addEventListener("click", () => {
        state.activeGuideCat = cat.id;
        renderGuideCategories();
        renderGuideContent();
      });
      container.appendChild(btn);
    }
  }

  function renderGuideContent() {
    const lang = state.lang;
    const cat = GUIDE_DATA.find((c) => c.id === state.activeGuideCat) || GUIDE_DATA[0];

    document.getElementById("guide-cat-title").textContent = lang === "ru" ? cat.titleRu : cat.titleEn;
    document.getElementById("guide-cat-desc").textContent = lang === "ru" ? cat.descRu : cat.descEn;

    const safeList = document.getElementById("guide-safe-list");
    clearNode(safeList);
    for (const item of lang === "ru" ? cat.safeRu : cat.safeEn) safeList.appendChild(el("li", "", item));

    const redList = document.getElementById("guide-red-list");
    clearNode(redList);
    for (const item of lang === "ru" ? cat.redRu : cat.redEn) redList.appendChild(el("li", "", item));

    const items = lang === "ru" ? cat.checklistRu : cat.checklistEn;
    const checkedMap = state.checklist[cat.id] || {};
    const checklistEl = document.getElementById("guide-checklist");
    clearNode(checklistEl);

    let doneCount = 0;
    items.forEach((labelText, idx) => {
      const isChecked = Boolean(checkedMap[idx]);
      if (isChecked) doneCount += 1;
      const row = el("label", "check-row" + (isChecked ? " is-checked" : ""));
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = isChecked;
      cb.addEventListener("change", () => {
        if (!state.checklist[cat.id]) state.checklist[cat.id] = {};
        state.checklist[cat.id][idx] = cb.checked;
        saveJson(CHECKLIST_KEY, state.checklist);
        renderGuideContent();
      });
      row.appendChild(cb);
      row.appendChild(el("span", "", labelText));
      checklistEl.appendChild(row);
    });

    document.getElementById("guide-progress").textContent = `${doneCount} / ${items.length}`;

    const rulesEl = document.getElementById("guide-rules-list");
    clearNode(rulesEl);
    for (const r of cat.rules) {
      const box = el("div", "rule-map-item");
      box.appendChild(el("div", "rule-code", r.code));
      box.appendChild(el("p", "rule-note", lang === "ru" ? r.ru : r.en));
      rulesEl.appendChild(box);
    }
  }

  /* ================= SELLER MODE ENGINE ================= */
  const TX_CATEGORIES = [
    { value: "retail", ru: "Ритейл", en: "Retail" },
    { value: "saas", ru: "SaaS-подписки", en: "SaaS" },
    { value: "travel", ru: "Путешествия", en: "Travel" },
    { value: "food_delivery", ru: "Доставка еды", en: "Food Delivery" },
    { value: "crypto_exchange", ru: "Криптобиржа", en: "Crypto Exchange" },
    { value: "digital_goods", ru: "Цифровые товары", en: "Digital Goods" },
    { value: "electronics", ru: "Электроника", en: "Electronics" },
    { value: "gaming", ru: "Игры и донаты", en: "Gaming" },
  ];

  const TX_PRESETS = [
    {
      id: "legit",
      ru: "1. Обычная покупка",
      en: "1. Legitimate Purchase",
      data: { amount: "84.50", currency: "USD", category: "retail", email: "claire.bennett@gmail.com", cardCountry: "US", ip: "172.58.12.44", ipCountry: "US", age: "420", hour: "14", velocity: "0", newDevice: false },
    },
    {
      id: "geo_dev",
      ru: "2. Чужой IP + новое устройство",
      en: "2. Geo Mismatch + New Device",
      data: { amount: "620.00", currency: "USD", category: "electronics", email: "m.kuznetsov@yandex.ru", cardCountry: "KZ", ip: "185.220.101.14", ipCountry: "DE", age: "45", hour: "16", velocity: "1", newDevice: true },
    },
    {
      id: "velocity",
      ru: "3. Атака подбором карт",
      en: "3. Velocity Card Testing",
      data: { amount: "240.00", currency: "USD", category: "digital_goods", email: "cardtest88@mailinator.com", cardCountry: "GB", ip: "91.198.174.192", ipCountry: "NL", age: "2", hour: "11", velocity: "5", newDevice: true },
    },
    {
      id: "crypto_night",
      ru: "4. Крупный крипто-платёж ночью",
      en: "4. High-Ticket Crypto Night",
      data: { amount: "2450.00", currency: "USD", category: "crypto_exchange", email: "fastdrop@tempmail.com", cardCountry: "US", ip: "45.134.26.78", ipCountry: "RU", age: "1", hour: "3", velocity: "2", newDevice: true },
    },
  ];

  const CURRENCY_RATES = { USD: 1.0, EUR: 1.08, GBP: 1.27, KZT: 0.0021, RUB: 0.011, KGS: 0.0115 };
  const HIGH_RISK_CATS = ["crypto_exchange", "digital_goods", "electronics", "gaming"];

  function scoreTransactionClientSide() {
    const start = performance.now();
    const amount = Math.max(0, parseFloat(document.getElementById("tx-amount").value) || 0);
    const currency = (document.getElementById("tx-currency").value || "USD").toUpperCase();
    const category = document.getElementById("tx-category").value || "retail";
    const email = (document.getElementById("tx-email").value || "").trim().toLowerCase();
    const cardCountry = (document.getElementById("tx-card-country").value || "US").trim().toUpperCase();
    const ipCountry = (document.getElementById("tx-ip-country").value || "US").trim().toUpperCase();
    const accountAge = Math.max(0, parseInt(document.getElementById("tx-age").value, 10) || 0);
    const hour = Math.min(23, Math.max(0, parseInt(document.getElementById("tx-hour").value, 10) || 0));
    const velocity = Math.max(0, parseInt(document.getElementById("tx-velocity").value, 10) || 0);
    const isNewDevice = Boolean(document.getElementById("tx-new-device").checked);

    const amountUsd = amount * (CURRENCY_RATES[currency] || 1.0);
    const geoMismatch = Boolean(cardCountry && ipCountry && ipCountry !== "LOCAL" && cardCountry !== ipCountry);
    const isNight = hour <= 5;
    const isHighRiskCat = HIGH_RISK_CATS.includes(category);
    const disposableEmail = isDisposableEmail(email);

    const ruleReasons = [];
    let ruleScore = 0;

    if (geoMismatch) {
      ruleScore += 25;
      ruleReasons.push({ source: "RULE", impact: 25, titleRu: "Несовпадение ГЕО (карта / IP)", titleEn: "Card & IP Geo Mismatch", descRu: `Карта (${cardCountry}) vs IP (${ipCountry}).`, descEn: `Card (${cardCountry}) vs IP (${ipCountry}).` });
    }
    if (velocity >= 2) {
      const impact = velocity >= 4 ? 50 : 35;
      ruleScore += impact;
      ruleReasons.push({ source: "RULE", impact, titleRu: "Всплеск частоты операций (Velocity)", titleEn: "Velocity Spike (10m Window)", descRu: `${velocity} попыток за 10 минут.`, descEn: `${velocity} attempts within 10 minutes.` });
    }
    if (amountUsd >= 1200) {
      ruleScore += 25;
      ruleReasons.push({ source: "RULE", impact: 25, titleRu: "Аномально высокая сумма", titleEn: "High Amount Anomaly", descRu: `Эквивалент $${amountUsd.toFixed(2)} USD >= $1200.`, descEn: `Value $${amountUsd.toFixed(2)} USD >= $1200.` });
    }
    if (accountAge <= 7 && isHighRiskCat) {
      ruleScore += 20;
      ruleReasons.push({ source: "RULE", impact: 20, titleRu: "Новый аккаунт в рисковой категории", titleEn: "New Account in High-Risk Category", descRu: `Возраст ${accountAge} дн. (${category}).`, descEn: `Tenure ${accountAge}d (${category}).` });
    }
    if (isNewDevice && geoMismatch) {
      ruleScore += 20;
      ruleReasons.push({ source: "RULE", impact: 20, titleRu: "Новое устройство с зарубежного IP", titleEn: "New Device on Foreign IP", descRu: "Новое устройство + ГЕО-несовпадение.", descEn: "New device + foreign IP mismatch." });
    }
    if (disposableEmail) {
      ruleScore += 20;
      ruleReasons.push({ source: "RULE", impact: 20, titleRu: "Одноразовый email-адрес", titleEn: "Disposable Email Domain", descRu: "Домен временной почты.", descEn: "Disposable inbox provider." });
    }
    if (isNight && amountUsd >= 400) {
      ruleScore += 15;
      ruleReasons.push({ source: "RULE", impact: 15, titleRu: "Крупная ночная транзакция", titleEn: "Nighttime High-Ticket Purchase", descRu: `Время ${hour}:00, сумма $${amountUsd.toFixed(2)}.`, descEn: `Hour ${hour}:00, amount $${amountUsd.toFixed(2)}.` });
    }
    ruleScore = Math.min(100, ruleScore);

    const mlContribs = [
      { val: geoMismatch ? 1.35 : -0.35, titleRu: "ML: Сетевое отклонение (ГЕО)", titleEn: "ML: Network Geo Divergence", descRu: "Географическая аномалия между картой и IP.", descEn: "Card-to-IP country gap." },
      { val: velocity >= 3 ? 1.65 : velocity >= 1 ? 0.45 : -0.4, titleRu: "ML: Паттерн серийной активности", titleEn: "ML: Burst Velocity Pattern", descRu: "Серия попыток в 10-минутном окне.", descEn: "10-minute transaction burst." },
      { val: amountUsd >= 1000 ? 0.95 : amountUsd >= 400 ? 0.35 : -0.25, titleRu: "ML: Размер чека", titleEn: "ML: Ticket Size Deviation", descRu: "Нормализованная сумма в USD.", descEn: "Normalized USD amount." },
      { val: accountAge <= 7 ? 0.9 : accountAge <= 30 ? 0.3 : -0.45, titleRu: "ML: Малый возраст аккаунта", titleEn: "ML: Thin Account Tenure", descRu: "Недостаточная история профиля.", descEn: "Short account tenure." },
    ];
    const logit = mlContribs.reduce((acc, c) => acc + c.val, -1.35);
    const mlScore = Math.min(100, Math.max(0, (1 / (1 + Math.exp(-logit))) * 100));

    const mlReasons = mlContribs
      .filter((c) => c.val > 0.25)
      .sort((a, b) => b.val - a.val)
      .slice(0, 2)
      .map((c) => ({ source: "ML", impact: Number((c.val * 14.5).toFixed(1)), titleRu: c.titleRu, titleEn: c.titleEn, descRu: c.descRu, descEn: c.descEn }));

    const rawScore = Math.min(100, Math.max(0, mlScore * 0.55 + ruleScore * 0.45));
    const riskScore = ruleScore >= 75 || mlScore >= 88 ? Math.min(100, Math.max(rawScore, 70)) : rawScore;
    const verdict = riskScore >= 70 ? "BLOCK" : riskScore >= 35 ? "REVIEW" : "APPROVE";

    const allReasons = [...ruleReasons, ...mlReasons].sort((a, b) => b.impact - a.impact);
    const latencyMs = Math.max(0.05, performance.now() - start);
    renderTxResult({ amountUsd, mlScore, ruleScore, riskScore, verdict, reasons: allReasons, latencyMs });
  }

  function renderTxResult(res) {
    const lang = state.lang;
    document.getElementById("tx-res-usd").textContent = `$${res.amountUsd.toFixed(2)} USD`;
    document.getElementById("tx-res-final").textContent = res.riskScore.toFixed(1);
    document.getElementById("tx-res-ml").textContent = res.mlScore.toFixed(1);
    document.getElementById("tx-res-rule").textContent = res.ruleScore.toFixed(1);
    document.getElementById("tx-res-latency").textContent = `${res.latencyMs.toFixed(2)} ms`;

    const badge = document.getElementById("tx-res-badge");
    badge.textContent = verdictDisplay(res.verdict, lang);
    badge.className = "badge " + verdictCssClass(res.verdict);

    const bar = document.getElementById("tx-res-bar");
    bar.style.width = `${res.riskScore}%`;
    bar.className = "progress-fill " + fillCssClass(res.verdict);

    const list = document.getElementById("tx-res-factors");
    clearNode(list);
    if (res.reasons.length === 0) {
      list.appendChild(el("div", "empty-box", UI_TEXT[lang].txNoFactors));
      return;
    }
    for (const r of res.reasons) {
      const card = el("div", "factor-item");
      const head = el("div", "factor-head");
      const left = el("div", "factor-left");
      left.appendChild(el("span", r.source === "ML" ? "source-tag source-tag-ml" : "source-tag", r.source));
      left.appendChild(el("span", "factor-title", lang === "ru" ? r.titleRu : r.titleEn));
      head.appendChild(left);
      head.appendChild(el("span", "factor-impact mono", `+${r.impact.toFixed(1)}`));
      card.appendChild(head);
      card.appendChild(el("p", "factor-desc", lang === "ru" ? r.descRu : r.descEn));
      list.appendChild(card);
    }
  }

  async function toggleLocalBackend(enabled) {
    const statusPill = document.getElementById("backend-status");
    const useIpBtn = document.getElementById("tx-use-my-ip");
    if (!enabled) {
      state.backendConnected = false;
      state.backendIp = null;
      statusPill.textContent = "Offline";
      statusPill.className = "status-pill mono";
      useIpBtn.disabled = true;
      return;
    }
    statusPill.textContent = "Connecting...";
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 2000);
    try {
      const resp = await fetch("http://127.0.0.1:8000/api/v1/network/ip", { signal: controller.signal });
      clearTimeout(timer);
      if (!resp.ok) throw new Error("HTTP " + resp.status);
      const data = await resp.json();
      state.backendConnected = true;
      state.backendIp = { ip: String(data.ip || "127.0.0.1"), country_code: String(data.country_code || "LOCAL") };
      statusPill.textContent = `Connected (${state.backendIp.ip} · ${state.backendIp.country_code})`;
      statusPill.className = "status-pill mono is-online";
      useIpBtn.disabled = false;
    } catch (_) {
      clearTimeout(timer);
      state.backendConnected = false;
      state.backendIp = null;
      statusPill.textContent = state.lang === "ru" ? "Локальный API недоступен" : "Local API unreachable";
      statusPill.className = "status-pill mono is-error";
      useIpBtn.disabled = true;
    }
  }

  /* ================= IP GUARD DEMO ================= */
  function renderTrustedIps() {
    const box = document.getElementById("ipg-trusted-list");
    clearNode(box);
    const lang = state.lang;
    state.trustedIps.forEach((ip) => {
      const row = el("div", "trusted-ip-row");
      row.appendChild(el("span", "mono", ip));
      const btn = el("button", "btn-ghost", lang === "ru" ? "Отозвать" : "Revoke");
      btn.type = "button";
      btn.disabled = state.trustedIps.length <= 1;
      btn.addEventListener("click", () => {
        if (state.trustedIps.length <= 1) return;
        state.trustedIps = state.trustedIps.filter((item) => item !== ip);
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
      statusBox.textContent =
        lang === "ru"
          ? `AUTHENTICATED: IP ${ip} (${country}) найден в списке trusted_ips. Вход разрешён.`
          : `AUTHENTICATED: IP ${ip} (${country}) is in trusted_ips. Login granted.`;
      statusBox.className = "subpanel subpanel-safe safe-text mono";
    } else {
      const code = String(Math.floor(100000 + Math.random() * 900000));
      state.activeChallenge = { ip, country, code };
      statusBox.textContent =
        lang === "ru"
          ? `IP_CONFIRMATION_REQUIRED: Незнакомый IP ${ip} (${country}) заблокирован до подтверждения.`
          : `IP_CONFIRMATION_REQUIRED: Unfamiliar IP ${ip} (${country}) blocked pending 6-digit code.`;
      statusBox.className = "subpanel subpanel-risk risk-text mono";
      document.getElementById("ipg-challenge-desc").textContent =
        lang === "ru"
          ? `Отправлен 6-значный код подтверждения для IP ${ip} (${country}) на a***@veriflow.io.`
          : `Sent a 6-digit confirmation code for IP ${ip} (${country}) to a***@veriflow.io.`;
      document.getElementById("ipg-demo-code").textContent =
        (lang === "ru" ? "Демо-код безопасности: " : "Demo security hint code: ") + code;
      document.getElementById("ipg-code-input").value = "";
      challengeBox.classList.remove("is-hidden");
    }
  }

  function verifyIpChallenge() {
    if (!state.activeChallenge) return;
    const entered = document.getElementById("ipg-code-input").value.trim();
    const statusBox = document.getElementById("ipg-status-box");
    const challengeBox = document.getElementById("ipg-challenge-box");
    const lang = state.lang;

    if (entered !== state.activeChallenge.code) {
      statusBox.textContent = lang === "ru" ? "Неверный 6-значный код подтверждения." : "Invalid 6-digit verification code.";
      return;
    }
    if (!state.trustedIps.includes(state.activeChallenge.ip)) {
      state.trustedIps.push(state.activeChallenge.ip);
    }
    const confirmedIp = state.activeChallenge.ip;
    state.activeChallenge = null;
    challengeBox.classList.add("is-hidden");
    statusBox.textContent =
      lang === "ru"
        ? `VERIFIED: IP ${confirmedIp} добавлен в trusted_ips. Сессия активирована.`
        : `VERIFIED: IP ${confirmedIp} added to trusted_ips. Session authenticated.`;
    statusBox.className = "subpanel subpanel-safe safe-text mono";
    renderTrustedIps();
  }

  /* ================= ARCH & TEAM ================= */
  const STACK_ROWS = [
    { layerRu: "Backend API", layerEn: "Backend API", tech: "Rust · Axum 0.7 · Tokio · Tower-HTTP CORS" },
    { layerRu: "TLS и сеть", layerEn: "TLS & Networking", tech: "Reqwest 0.12 · Rustls-TLS (zero C deps)" },
    { layerRu: "ML + Dual Engines", layerEn: "ML + Dual Engines", tech: "Buyer + Seller Engines · 24 Stumps + Logistic Regression" },
    { layerRu: "Frontend SPA", layerEn: "Frontend SPA", tech: "Leptos 0.6 (CSR) · WebAssembly · PWA manifest.json" },
    { layerRu: "Auth, IP Guard & DB", layerEn: "Auth, IP Guard & DB", tech: "Firebase Auth REST · Cloud Firestore REST v1" },
  ];

  const TEAM_ROSTER = [
    { name: "Жанара", handle: "@batinmaster", roleRu: "Project Manager", roleEn: "Project Manager" },
    { name: "Сальма", handle: "@salma_nazar", roleRu: "Designer (UI/UX)", roleEn: "Designer (UI/UX)" },
    { name: "Бегимай", handle: "@loatheoncyrillic", roleRu: "Pitcher", roleEn: "Pitcher" },
    { name: "Бибол", handle: "@CiLaNiM", roleRu: "Frontend-разработка", roleEn: "Frontend Developer" },
    { name: "Суля", handle: "@k_d_r_v", roleRu: "Backend-разработка", roleEn: "Backend Developer" },
  ];

  function renderArchAndTeam() {
    const lang = state.lang;
    const stackList = document.getElementById("arch-stack-list");
    clearNode(stackList);
    for (const row of STACK_ROWS) {
      const item = el("div", "stack-row");
      item.appendChild(el("span", "stack-layer", lang === "ru" ? row.layerRu : row.layerEn));
      item.appendChild(el("span", "stack-tech mono", row.tech));
      stackList.appendChild(item);
    }

    const teamGrid = document.getElementById("arch-team-grid");
    clearNode(teamGrid);
    for (const member of TEAM_ROSTER) {
      const card = el("div", "team-card");
      card.appendChild(el("div", "team-name", member.name));
      card.appendChild(el("div", "team-handle mono", member.handle));
      card.appendChild(el("div", "team-role", lang === "ru" ? member.roleRu : member.roleEn));
      teamGrid.appendChild(card);
    }
  }

  /* ================= NAVIGATION & SHELL ================= */
  function renderGatewayPoints() {
    const pts = GATEWAY_POINTS[state.lang];
    const bList = document.getElementById("gw-buyer-points");
    const sList = document.getElementById("gw-seller-points");
    clearNode(bList);
    clearNode(sList);
    for (const p of pts.buyer) bList.appendChild(el("li", "", p));
    for (const p of pts.seller) sList.appendChild(el("li", "", p));
  }

  function renderNav() {
    const role = state.role || "buyer";
    const items = NAV_BY_ROLE[role];
    const lang = state.lang;

    const desktopNav = document.getElementById("desktop-nav");
    const mobileNav = document.getElementById("mobile-nav");
    clearNode(desktopNav);
    clearNode(mobileNav);

    for (const item of items) {
      const label = lang === "ru" ? item.ru : item.en;
      const dBtn = el("button", "nav-tab" + (state.activeTab === item.id ? " is-active" : ""), label);
      dBtn.type = "button";
      dBtn.addEventListener("click", () => switchTab(item.id));
      desktopNav.appendChild(dBtn);

      const mBtn = el("button", "mobile-nav-btn" + (state.activeTab === item.id ? " is-active" : ""), label);
      mBtn.type = "button";
      mBtn.addEventListener("click", () => switchTab(item.id));
      mobileNav.appendChild(mBtn);
    }

    document.getElementById("nav-role-badge").textContent =
      role === "buyer"
        ? lang === "ru"
          ? "Режим Покупателя"
          : "Buyer Mode"
        : lang === "ru"
        ? "Режим Продавца"
        : "Seller Mode";
  }

  function switchTab(tabId) {
    state.activeTab = tabId;
    document.querySelectorAll(".tab-panel").forEach((panel) => {
      panel.classList.toggle("is-active", panel.id === "panel-" + tabId);
    });
    renderNav();
  }

  function enterRole(role) {
    state.role = role;
    saveVisitRole(role);
    document.getElementById("role-gateway").classList.add("is-hidden");
    document.getElementById("app-shell").classList.remove("is-hidden");
    switchTab(role === "buyer" ? "buyer-home" : "seller-scorer");
  }

  function openRoleGateway() {
    state.role = null;
    saveVisitRole(null);
    document.getElementById("app-shell").classList.add("is-hidden");
    document.getElementById("role-gateway").classList.remove("is-hidden");
  }

  function populateSelect(selectId, options) {
    const select = document.getElementById(selectId);
    const prev = select.value;
    clearNode(select);
    for (const opt of options) {
      const o = document.createElement("option");
      o.value = opt.value;
      o.textContent = state.lang === "ru" ? opt.ru : opt.en;
      select.appendChild(o);
    }
    if (prev && options.some((o) => o.value === prev)) select.value = prev;
  }

  function renderBuyerPresets() {
    const box = document.getElementById("buyer-presets");
    clearNode(box);
    for (const preset of BUYER_PRESETS) {
      const btn = el("button", "preset-btn", state.lang === "ru" ? preset.ru : preset.en);
      btn.type = "button";
      btn.addEventListener("click", () => {
        state.platform = preset.platform;
        document.querySelectorAll(".platform-chip").forEach((c) => {
          c.classList.toggle("is-active", c.getAttribute("data-platform") === preset.platform);
        });
        const d = preset.data;
        document.getElementById("bc-target").value = d.target;
        document.getElementById("bc-seller-price").value = d.sellerPrice;
        document.getElementById("bc-market-price").value = d.marketPrice;
        document.getElementById("bc-currency").value = d.currency;
        document.getElementById("bc-age").value = d.age;
        document.getElementById("bc-reviews").value = d.reviews;
        document.getElementById("bc-rating").value = d.rating;
        document.getElementById("bc-email").value = d.email;
        document.getElementById("bc-prepay").checked = d.prepay;
        document.getElementById("bc-no-pickup").checked = d.noPickup;
        document.getElementById("bc-personal-card").checked = d.personalCard;
        document.getElementById("bc-stock-photos").checked = d.stockPhotos;
        renderBuyerTargetHints();
        evaluateBuyerCheck(true);
        switchTab("buyer-result");
      });
      box.appendChild(btn);
    }
  }

  function renderTxPresets() {
    const container = document.getElementById("tx-presets");
    clearNode(container);
    for (const preset of TX_PRESETS) {
      const btn = el("button", "preset-btn", state.lang === "ru" ? preset.ru : preset.en);
      btn.type = "button";
      btn.addEventListener("click", () => {
        const d = preset.data;
        document.getElementById("tx-amount").value = d.amount;
        document.getElementById("tx-currency").value = d.currency;
        document.getElementById("tx-category").value = d.category;
        document.getElementById("tx-email").value = d.email;
        document.getElementById("tx-card-country").value = d.cardCountry;
        document.getElementById("tx-ip").value = d.ip;
        document.getElementById("tx-ip-country").value = d.ipCountry;
        document.getElementById("tx-age").value = d.age;
        document.getElementById("tx-hour").value = d.hour;
        document.getElementById("tx-velocity").value = d.velocity;
        document.getElementById("tx-new-device").checked = d.newDevice;
        scoreTransactionClientSide();
      });
      container.appendChild(btn);
    }
  }

  function applyTranslations() {
    const dict = UI_TEXT[state.lang];
    document.documentElement.lang = state.lang;
    document.title = dict.pageTitle;

    document.querySelectorAll("[data-i18n]").forEach((node) => {
      const key = node.getAttribute("data-i18n");
      if (dict[key]) node.textContent = dict[key];
    });

    document.querySelectorAll(".lang-btn").forEach((btn) => {
      btn.classList.toggle("is-active", btn.getAttribute("data-lang") === state.lang);
    });

    renderGatewayPoints();
    populateSelect("tx-category", TX_CATEGORIES);
    renderBuyerPresets();
    renderBuyerStaticBlocks();
    renderBuyerTargetHints();
    renderGuideCategories();
    renderGuideContent();
    renderBuyerHistory();
    renderTxPresets();
    renderTrustedIps();
    renderArchAndTeam();
    renderNav();
    if (state.currentReport) renderBuyerReport();
    scoreTransactionClientSide();
  }

  function init() {
    document.querySelectorAll(".lang-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.lang = btn.getAttribute("data-lang") === "en" ? "en" : "ru";
        saveLang(state.lang);
        applyTranslations();
      });
    });

    document.getElementById("btn-enter-buyer").addEventListener("click", () => enterRole("buyer"));
    document.getElementById("btn-enter-seller").addEventListener("click", () => enterRole("seller"));
    document.getElementById("btn-switch-role").addEventListener("click", openRoleGateway);

    document.querySelectorAll(".platform-chip").forEach((chip) => {
      chip.addEventListener("click", () => {
        state.platform = chip.getAttribute("data-platform") || "instagram";
        document.querySelectorAll(".platform-chip").forEach((c) => {
          c.classList.toggle("is-active", c === chip);
        });
      });
    });

    document.getElementById("bc-toggle-details").addEventListener("click", () => {
      state.detailsOpen = !state.detailsOpen;
      document.getElementById("bc-deal-details").classList.toggle("is-hidden", !state.detailsOpen);
    });

    document.getElementById("bc-target").addEventListener("input", renderBuyerTargetHints);

    document.getElementById("buyer-check-form").addEventListener("submit", (e) => {
      e.preventDefault();
      evaluateBuyerCheck(true);
      switchTab("buyer-result");
    });

    document.getElementById("btn-back-buyer-home").addEventListener("click", () => switchTab("buyer-home"));
    document.getElementById("btn-open-guide-from-home").addEventListener("click", () => switchTab("buyer-guide"));
    document.getElementById("btn-blog-to-seller").addEventListener("click", () => enterRole("seller"));

    document.querySelectorAll("[data-result-tab]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const tab = btn.getAttribute("data-result-tab");
        state.activeResultTab = tab;
        document.querySelectorAll("[data-result-tab]").forEach((b) => {
          b.classList.toggle("is-active", b.getAttribute("data-result-tab") === tab);
        });
        document.querySelectorAll(".subtab-pane").forEach((p) => {
          p.classList.toggle("is-active", p.id === "br-pane-" + tab);
        });
      });
    });

    document.getElementById("btn-report-scam").addEventListener("click", () => {
      if (!state.currentReport) return;
      const norm = state.currentReport.normalized;
      state.complaints[norm] = Number(state.complaints[norm] || 0) + 1;
      saveJson(COMPLAINTS_KEY, state.complaints);
      evaluateBuyerCheck(true);
    });

    document.getElementById("btn-confirm-trust").addEventListener("click", () => {
      if (!state.currentReport) return;
      const norm = state.currentReport.normalized;
      state.complaints[norm] = Math.max(0, Number(state.complaints[norm] || 0) - 1);
      saveJson(COMPLAINTS_KEY, state.complaints);
      evaluateBuyerCheck(true);
    });

    document.getElementById("btn-clear-buyer-history").addEventListener("click", () => {
      state.history = [];
      saveJson(HISTORY_KEY, []);
      renderBuyerHistory();
    });

    document.getElementById("guide-reset-btn").addEventListener("click", () => {
      delete state.checklist[state.activeGuideCat];
      saveJson(CHECKLIST_KEY, state.checklist);
      renderGuideContent();
    });

    document.getElementById("tx-scorer-form").addEventListener("submit", (e) => {
      e.preventDefault();
      scoreTransactionClientSide();
    });

    document.getElementById("backend-toggle").addEventListener("change", (e) => {
      toggleLocalBackend(e.target.checked);
    });

    document.getElementById("tx-use-my-ip").addEventListener("click", () => {
      if (state.backendIp) {
        document.getElementById("tx-ip").value = state.backendIp.ip;
        document.getElementById("tx-ip-country").value = state.backendIp.country_code;
        scoreTransactionClientSide();
      }
    });

    document.getElementById("ipg-btn-trusted").addEventListener("click", () => {
      document.getElementById("ipg-ip-input").value = state.trustedIps[0] || "194.152.38.14";
      document.getElementById("ipg-country-input").value = "KG";
    });

    document.getElementById("ipg-btn-unknown").addEventListener("click", () => {
      document.getElementById("ipg-ip-input").value = "185.220.101.14";
      document.getElementById("ipg-country-input").value = "DE";
    });

    document.getElementById("ipg-check-btn").addEventListener("click", simulateIpGuardLogin);
    document.getElementById("ipg-verify-btn").addEventListener("click", verifyIpChallenge);

    applyTranslations();
    evaluateBuyerCheck(false);

    if (state.role) {
      enterRole(state.role);
    } else {
      openRoleGateway();
    }
  }

  document.addEventListener("DOMContentLoaded", init);
})();
