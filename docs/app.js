(function () {
  "use strict";

  const LANG_KEY = "veriflow_docs_lang";
  const CHECKLIST_KEY = "veriflow_docs_checklist";

  const state = {
    lang: loadLang(),
    activeTab: "checker",
    activeGuideCat: "marketplaces",
    checklist: loadChecklist(),
    backendConnected: false,
    backendIp: null,
  };

  function loadLang() {
    try {
      const saved = localStorage.getItem(LANG_KEY);
      return saved === "en" ? "en" : "ru";
    } catch (_) {
      return "ru";
    }
  }

  function saveLang(lang) {
    try {
      localStorage.setItem(LANG_KEY, lang);
    } catch (_) {}
  }

  function loadChecklist() {
    try {
      const raw = localStorage.getItem(CHECKLIST_KEY);
      return raw ? JSON.parse(raw) : {};
    } catch (_) {
      return {};
    }
  }

  function saveChecklist() {
    try {
      localStorage.setItem(CHECKLIST_KEY, JSON.stringify(state.checklist));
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
      pageTitle: "VeriFlow — Портал проверки магазинов и антифрод-скоринг",
      brandSubtitle: "Проверка магазинов и антифрод",
      tabChecker: "Проверка магазина",
      tabGuide: "Гайд по магазинам",
      tabScorer: "Симулятор скоринга",
      tabArch: "Архитектура и команда",

      checkerTitle: "Проверка интернет-магазина перед оплатой",
      checkerSubtitle: "Оценка домена, возраста сайта, способов оплаты, ценовых аномалий и совпадения ГЕО.",
      checkerPresetsLabel: "Быстрые сценарии проверки",
      scUrlLabel: "URL или домен магазина",
      scCategoryLabel: "Категория магазина",
      scAgeLabel: "Возраст домена",
      scPaymentLabel: "Способ оплаты",
      scPriceLabel: "Ценовая аномалия",
      scLegalLabel: "Юрлицо и контакты",
      scGeoLabel: "Совпадение ГЕО",
      scSubmitBtn: "Проверить магазин",
      scResultTitle: "Результат оценки магазина",
      scRiskScoreLabel: "Индекс риска",
      scFactorsTitle: "Выявленные факторы",
      scNextStepsTitle: "Рекомендуемые действия",
      scNoFactors: "Признаков высокого риска не обнаружено.",

      guideTitle: "Гайд по проверке категорий магазинов",
      guideSubtitle: "Признаки надёжности, красные флаги, чек-лист покупателя и связь с правилами VeriFlow.",
      guideSafeTitle: "Признаки надёжного магазина",
      guideRedTitle: "Красные флаги",
      guideChecklistTitle: "Интерактивный чек-лист перед оплатой",
      guideResetBtn: "Сбросить",
      guideRulesTitle: "Связанные правила VeriFlow",
      guideRulesDesc: "Какие детерминированные правила и ML-признаки срабатывают при риске в этой категории.",

      scorerTitle: "Симулятор гибридного скоринга",
      scorerSubtitle: "Клиентская копия 8 ML-признаков и 7 правил VeriFlow с реальным замером времени.",
      scorerBackendToggle: "Подключить локальный Rust-бэкенд (127.0.0.1:8000)",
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

      archTitle: "Архитектура VeriFlow и команда",
      archSubtitle: "Полный стек на Rust без C-зависимостей: Axum, Tokio, Rustls, Leptos WASM и Cloud Firestore REST.",
      archRepoBtn: "Открыть репозиторий GitHub",
      archStackTitle: "Технологический стек (100% Rust)",
      archQuickstartTitle: "Локальный запуск",
      archQuickstartDesc: "Клонируйте репозиторий и запустите backend API и WASM-фронтенд.",
      archTeamTitle: "Команда проекта",
    },
    en: {
      pageTitle: "VeriFlow — Store Verification Portal & Risk Scoring",
      brandSubtitle: "Store Verification & Anti-Fraud",
      tabChecker: "Store Checker",
      tabGuide: "Verification Guide",
      tabScorer: "Live Risk Scorer",
      tabArch: "Architecture & Team",

      checkerTitle: "Pre-Payment Store Verification",
      checkerSubtitle: "Inspect domain reputation, site age, payment method, price anomalies, and geo consistency.",
      checkerPresetsLabel: "Quick Verification Scenarios",
      scUrlLabel: "Store URL or domain",
      scCategoryLabel: "Store Category",
      scAgeLabel: "Domain Age",
      scPaymentLabel: "Payment Method",
      scPriceLabel: "Price Anomaly",
      scLegalLabel: "Legal Entity & Contacts",
      scGeoLabel: "Geo Consistency",
      scSubmitBtn: "Verify Store",
      scResultTitle: "Store Risk Assessment",
      scRiskScoreLabel: "Store Risk Score",
      scFactorsTitle: "Triggered Risk Factors",
      scNextStepsTitle: "Recommended Next Steps",
      scNoFactors: "No elevated risk indicators detected.",

      guideTitle: "Store Category Verification Guide",
      guideSubtitle: "Trust signals, red flags, interactive buyer checklist, and VeriFlow rule mapping.",
      guideSafeTitle: "Safe Signs",
      guideRedTitle: "Red Flags",
      guideChecklistTitle: "Pre-Payment Verification Checklist",
      guideResetBtn: "Reset",
      guideRulesTitle: "Mapped VeriFlow Rules",
      guideRulesDesc: "Deterministic rules and ML signals triggered by risk patterns in this category.",

      scorerTitle: "Live Hybrid Risk Scorer",
      scorerSubtitle: "Client-side mirror of VeriFlow's 8-feature ML ensemble + 7 rules with real performance.now() timing.",
      scorerBackendToggle: "Connect Local Rust Backend (127.0.0.1:8000)",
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

      archTitle: "VeriFlow Architecture & Team",
      archSubtitle: "Zero-C-deps 100% Rust stack: Axum, Tokio, Rustls, Leptos WASM, and Cloud Firestore REST.",
      archRepoBtn: "Open GitHub Repository",
      archStackTitle: "Technology Stack (100% Rust)",
      archQuickstartTitle: "Local Quickstart",
      archQuickstartDesc: "Clone the repository and start the backend API and WASM frontend.",
      archTeamTitle: "Project Team",
    },
  };

  const VERDICT_LABELS = {
    ru: { APPROVE: "Одобрено (APPROVE)", REVIEW: "Проверка (REVIEW)", BLOCK: "Блок (BLOCK)" },
    en: { APPROVE: "Approve", REVIEW: "Review", BLOCK: "Block" },
  };

  const STORE_OPTIONS = {
    category: [
      { value: "marketplaces", ru: "Маркетплейсы (WB / Ozon / Amazon)", en: "Marketplaces (WB / Ozon / Amazon)" },
      { value: "electronics", ru: "Электроника и техника", en: "Electronics & Tech" },
      { value: "digital_goods", ru: "Цифровые товары и игры", en: "Digital Goods & Gaming" },
      { value: "social_commerce", ru: "Магазины в Instagram / Telegram", en: "Instagram / Telegram Shops" },
      { value: "crypto_p2p", ru: "Криптообменники и P2P", en: "Crypto Exchanges & P2P" },
      { value: "crossborder_saas", ru: "Зарубежные бутики и SaaS", en: "Cross-Border & SaaS" },
    ],
    age: [
      { value: "gt_6m", ru: "Старше 6 месяцев", en: "Older than 6 months" },
      { value: "1_6m", ru: "От 1 до 6 месяцев", en: "1 to 6 months" },
      { value: "lt_30d", ru: "Менее 30 дней", en: "Less than 30 days" },
    ],
    payment: [
      { value: "3ds_gateway", ru: "Карта с 3-D Secure / официальный эквайринг", en: "3-DS Card / Official Gateway" },
      { value: "cod", ru: "Оплата при получении (после проверки)", en: "Cash on Delivery" },
      { value: "p2p_card", ru: "P2P-перевод на личную карту", en: "P2P Transfer to Personal Card" },
      { value: "crypto_only", ru: "Только криптовалюта (без возврата)", en: "Crypto-Only (Irreversible)" },
    ],
    price: [
      { value: "normal", ru: "Рыночная цена", en: "Normal Market Price" },
      { value: "discount_40_60", ru: "Скидка 40%–60% от рынка", en: "40%–60% Below Market" },
      { value: "discount_70_plus", ru: "Аномально дёшево (-70% и ниже)", en: "-70%+ Below Market" },
    ],
    legal: [
      { value: "verified_legal", ru: "Есть ИНН/БИН, оферта и корпоративный email", en: "Company ID, Terms & Corporate Email" },
      { value: "messenger_only", ru: "Только мессенджер / бесплатная почта", en: "Messenger / Free Email Only" },
      { value: "no_contacts", ru: "Одноразовый email / нет реквизитов", en: "Disposable Email / No Contacts" },
    ],
    geo: [
      { value: "same_country", ru: "Страна карты и сервера магазина совпадают", en: "Same Country (Card & Store/IP)" },
      { value: "geo_mismatch", ru: "Несовпадение страны карты и IP магазина", en: "Card vs Store/IP Geo Mismatch" },
    ],
  };

  const STORE_PRESETS = [
    {
      id: "safe_marketplace",
      ru: "1. Надёжный маркетплейс",
      en: "1. Safe Marketplace",
      data: {
        url: "https://www.ozon.ru",
        category: "marketplaces",
        age: "gt_6m",
        payment: "3ds_gateway",
        price: "normal",
        legal: "verified_legal",
        geo: "same_country",
      },
    },
    {
      id: "fake_iphone",
      ru: "2. Фейковый iPhone -70%",
      en: "2. Fake iPhone -70% Site",
      data: {
        url: "http://apple-iphone-sale.xyz",
        category: "electronics",
        age: "lt_30d",
        payment: "p2p_card",
        price: "discount_70_plus",
        legal: "no_contacts",
        geo: "geo_mismatch",
      },
    },
    {
      id: "insta_drop",
      ru: "3. Instagram-магазин на дроп-карту",
      en: "3. Instagram Drop-Card Shop",
      data: {
        url: "https://trend-store-drop.shop",
        category: "social_commerce",
        age: "lt_30d",
        payment: "p2p_card",
        price: "discount_40_60",
        legal: "messenger_only",
        geo: "same_country",
      },
    },
    {
      id: "shady_keys",
      ru: "4. Сомнительные ключи игр",
      en: "4. Shady Game Keys Site",
      data: {
        url: "https://xn--steam-kys-e1a.top",
        category: "digital_goods",
        age: "1_6m",
        payment: "crypto_only",
        price: "discount_40_60",
        legal: "no_contacts",
        geo: "geo_mismatch",
      },
    },
    {
      id: "offshore_crypto",
      ru: "5. Офшорный криптообменник",
      en: "5. Offshore Crypto Exchange",
      data: {
        url: "http://185.220.101.14/exchange",
        category: "crypto_p2p",
        age: "lt_30d",
        payment: "crypto_only",
        price: "normal",
        legal: "no_contacts",
        geo: "geo_mismatch",
      },
    },
  ];

  const RISKY_TLDS = ["xyz", "top", "shop", "click", "icu", "cfd", "buzz", "gq", "tk", "ml"];

  const KNOWN_BRANDS = [
    { brand: "wildberries", official: ["wildberries.ru", "wildberries.kz", "wb.ru"] },
    { brand: "ozon", official: ["ozon.ru", "ozon.kz", "ozon.by"] },
    { brand: "kaspi", official: ["kaspi.kz"] },
    { brand: "amazon", official: ["amazon.com", "amazon.de", "amazon.co.uk"] },
    { brand: "apple", official: ["apple.com"] },
    { brand: "steam", official: ["steampowered.com", "steamcommunity.com"] },
    { brand: "aliexpress", official: ["aliexpress.com", "aliexpress.ru"] },
    { brand: "binance", official: ["binance.com"] },
    { brand: "avito", official: ["avito.ru"] },
    { brand: "dns", official: ["dns-shop.ru"] },
  ];

  function levenshtein(a, b) {
    const m = a.length;
    const n = b.length;
    const dp = Array.from({ length: m + 1 }, () => new Array(n + 1).fill(0));
    for (let i = 0; i <= m; i++) dp[i][0] = i;
    for (let j = 0; j <= n; j++) dp[0][j] = j;
    for (let i = 1; i <= m; i++) {
      for (let j = 1; j <= n; j++) {
        const cost = a[i - 1] === b[j - 1] ? 0 : 1;
        dp[i][j] = Math.min(dp[i - 1][j] + 1, dp[i][j - 1] + 1, dp[i - 1][j - 1] + cost);
      }
    }
    return dp[m][n];
  }

  function parseStoreUrl(raw) {
    let input = (raw || "").trim();
    let hasExplicitHttp = /^http:\/\//i.test(input);
    let hasExplicitHttps = /^https:\/\//i.test(input);
    if (!/^https?:\/\//i.test(input)) {
      input = "https://" + input;
    }
    let hostname = "";
    let protocol = "https:";
    try {
      const parsed = new URL(input);
      hostname = parsed.hostname.toLowerCase();
      protocol = parsed.protocol;
    } catch (_) {
      hostname = input.replace(/^https?:\/\//i, "").split("/")[0].split(":")[0].toLowerCase();
    }
    const isHttps = hasExplicitHttps || (!hasExplicitHttp && protocol === "https:");
    const isRawIp = /^\d{1,3}(\.\d{1,3}){3}$/.test(hostname);
    const isPunycode = hostname.includes("xn--");
    const parts = hostname.split(".").filter(Boolean);
    const tld = parts.length > 1 ? parts[parts.length - 1] : "";
    const sld = parts.length > 1 ? parts[parts.length - 2] : parts[0] || "";

    let typosquatBrand = null;
    if (hostname && !isRawIp) {
      for (const item of KNOWN_BRANDS) {
        const isOfficial = item.official.some(
          (off) => hostname === off || hostname.endsWith("." + off)
        );
        if (isOfficial) {
          typosquatBrand = null;
          break;
        }
        const normalizedSld = sld.replace(/0/g, "o").replace(/1/g, "i").replace(/3/g, "e");
        if (
          hostname.includes(item.brand) ||
          (sld.length >= 4 && levenshtein(normalizedSld, item.brand) <= 2)
        ) {
          typosquatBrand = item.brand;
          break;
        }
      }
    }

    return {
      raw: (raw || "").trim(),
      hostname,
      isHttps,
      isRawIp,
      isPunycode,
      tld,
      isRiskyTld: RISKY_TLDS.includes(tld),
      typosquatBrand,
    };
  }

  function evaluateStore() {
    const urlRaw = document.getElementById("sc-url").value;
    const category = document.getElementById("sc-category").value;
    const age = document.getElementById("sc-age").value;
    const payment = document.getElementById("sc-payment").value;
    const price = document.getElementById("sc-price").value;
    const legal = document.getElementById("sc-legal").value;
    const geo = document.getElementById("sc-geo").value;

    const hostInfo = parseStoreUrl(urlRaw);
    const factors = [];
    let score = 0;

    function addFactor(code, impact, titleRu, titleEn, descRu, descEn) {
      score += impact;
      factors.push({ code, impact, titleRu, titleEn, descRu, descEn });
    }

    if (!hostInfo.hostname) {
      addFactor(
        "INVALID_DOMAIN",
        40,
        "Некорректный домен",
        "Invalid Domain",
        "Не удалось распознать имя хоста из введённого адреса.",
        "Could not parse a valid hostname from the provided URL."
      );
    }
    if (!hostInfo.isHttps) {
      addFactor(
        "NO_HTTPS",
        20,
        "Отсутствует HTTPS (TLS)",
        "Missing HTTPS Encryption",
        "Передача данных по незащищённому HTTP повышает риск перехвата платёжной формы.",
        "Unencrypted HTTP exposes checkout inputs to interception."
      );
    }
    if (hostInfo.isRawIp) {
      addFactor(
        "RAW_IP_HOST",
        30,
        "Магазин размещён на прямом IP",
        "Direct IP Address Host",
        "Легитимные магазины не принимают оплату на сыром IP-адресе без домена.",
        "Legitimate storefronts do not operate checkout directly on a bare IP address."
      );
    }
    if (hostInfo.isPunycode) {
      addFactor(
        "PUNYCODE_IDN",
        25,
        "Punycode / подмена символов (xn--)",
        "Punycode Homograph Domain (xn--)",
        "Домен использует интернационализированную кодировку, что часто применяется для фишинга.",
        "IDN punycode domain detected, a common vector for homograph lookalike phishing."
      );
    }
    if (hostInfo.isRiskyTld) {
      addFactor(
        "RISKY_TLD",
        15,
        `Высокорисковая доменная зона (.${hostInfo.tld})`,
        `High-Risk TLD (.${hostInfo.tld})`,
        "Дешёвые доменные зоны массово используются однодневными витринами.",
        "Disposable top-level domain frequently abused by short-lived scam storefronts."
      );
    }
    if (hostInfo.typosquatBrand) {
      addFactor(
        "TYPOSQUATTING",
        35,
        `Имитация бренда (${hostInfo.typosquatBrand})`,
        `Brand Typosquatting (${hostInfo.typosquatBrand})`,
        "Имя домена мимикрирует под известный бренд, но не является официальным доменом.",
        "Domain resembles a well-known brand without matching its official domain."
      );
    }
    if (age === "lt_30d") {
      addFactor(
        "NEW_DOMAIN_LT30D",
        22,
        "Свежий домен (менее 30 дней)",
        "Newly Registered Domain (< 30d)",
        "Однодневные магазины обычно регистрируются за несколько дней до запуска рекламы.",
        "Newly registered domains under 30 days carry elevated storefront fraud risk."
      );
    } else if (age === "1_6m") {
      addFactor(
        "YOUNG_DOMAIN_1_6M",
        10,
        "Молодой домен (1–6 месяцев)",
        "Young Domain (1–6 months)",
        "История домена ограничена; стоит дополнительно проверить отзывы и юрлицо.",
        "Limited domain history; verify corporate registration and independent reviews."
      );
    }

    if (payment === "p2p_card") {
      addFactor(
        "P2P_PERSONAL_CARD",
        30,
        "Оплата P2P-переводом на карту физлица",
        "P2P Transfer to Personal Card",
        "Перевод на карту частного лица лишает покупателя банковского чарджбэка.",
        "Direct P2P card transfers bypass merchant acquiring and forfeit chargeback rights."
      );
    } else if (payment === "crypto_only") {
      addFactor(
        "CRYPTO_ONLY",
        25,
        "Только невозвратная криптовалюта",
        "Irreversible Crypto-Only Checkout",
        "Отсутствие карточного эквайринга не позволяет оспорить платёж при недоставке.",
        "No card gateway available; crypto transfers cannot be reversed via chargeback."
      );
    } else if (payment === "cod") {
      addFactor(
        "CASH_ON_DELIVERY",
        5,
        "Оплата при получении",
        "Cash on Delivery",
        "Безопаснее предоплаты, но проверьте товар до передачи денег курьеру.",
        "Lower prepayment risk, though goods should still be inspected before payment."
      );
    }

    if (price === "discount_70_plus") {
      addFactor(
        "PRICE_ANOMALY_70",
        28,
        "Критическая скидка (-70% и ниже)",
        "Extreme Price Anomaly (-70%+)",
        "Цена существенно ниже оптовой себестоимости — классическая приманка фейковых витрин.",
        "Pricing far below wholesale cost is a strong indicator of a non-delivery trap."
      );
    } else if (price === "discount_40_60") {
      addFactor(
        "PRICE_ANOMALY_40",
        14,
        "Подозрительная скидка (-40%..-60%)",
        "Suspicious Discount (-40%..-60%)",
        "Существенное отклонение от среднерыночной цены требует проверки происхождения товара.",
        "Large deviation below market pricing warrants extra verification of stock authenticity."
      );
    }

    if (legal === "no_contacts") {
      addFactor(
        "NO_LEGAL_ENTITY",
        25,
        "Нет реквизитов / одноразовый email",
        "Missing Legal Entity / Disposable Email",
        "Анонимный продавец без ИНН/БИН и официальных контактов не несёт юридической ответственности.",
        "No legal entity ID or verified support channel to escalate disputes."
      );
    } else if (legal === "messenger_only") {
      addFactor(
        "MESSENGER_ONLY",
        14,
        "Связь только в мессенджере",
        "Messenger / Free Email Only",
        "Отсутствуют юридические реквизиты и публичная оферта на домене.",
        "Communication restricted to chat apps without published legal registration."
      );
    }

    if (geo === "geo_mismatch") {
      addFactor(
        "STORE_GEO_MISMATCH",
        18,
        "Несовпадение ГЕО магазина и карты",
        "Store / IP vs Card Geo Mismatch",
        "Хостинг или IP витрины находится в иной юрисдикции, чем заявленный рынок и карта.",
        "Merchant infrastructure IP country diverges from your card and target market."
      );
    }

    if (category === "crypto_p2p" || category === "digital_goods" || category === "social_commerce") {
      addFactor(
        "HIGH_RISK_VERTICAL",
        6,
        "Высокорисковая категория витрины",
        "Elevated-Risk Store Category",
        "В данной категории статистика оспариваний и социальной инженерии выше среднего.",
        "This vertical carries higher historical chargeback and social-engineering rates."
      );
    }

    score = Math.min(100, Math.max(0, score));
    const verdict = score >= 65 ? "BLOCK" : score >= 30 ? "REVIEW" : "APPROVE";
    factors.sort((a, b) => b.impact - a.impact);

    renderStoreParsedHints(hostInfo);
    renderStoreResult(hostInfo, score, verdict, factors);
  }

  function renderStoreParsedHints(hostInfo) {
    const box = document.getElementById("sc-parsed-host");
    clearNode(box);
    const lang = state.lang;
    if (!hostInfo.hostname) {
      box.appendChild(el("span", "mini-tag mini-tag-danger", lang === "ru" ? "Хост не распознан" : "No host"));
      return;
    }
    box.appendChild(
      el(
        "span",
        "mini-tag mono",
        hostInfo.hostname
      )
    );
    box.appendChild(
      el(
        "span",
        hostInfo.isHttps ? "mini-tag mini-tag-safe mono" : "mini-tag mini-tag-danger mono",
        hostInfo.isHttps ? "HTTPS" : "HTTP"
      )
    );
    if (hostInfo.isRawIp) {
      box.appendChild(el("span", "mini-tag mini-tag-danger", lang === "ru" ? "Прямой IP" : "Raw IP"));
    }
    if (hostInfo.isPunycode) {
      box.appendChild(el("span", "mini-tag mini-tag-danger mono", "xn-- punycode"));
    }
    if (hostInfo.isRiskyTld) {
      box.appendChild(el("span", "mini-tag mini-tag-warn mono", "." + hostInfo.tld));
    }
    if (hostInfo.typosquatBrand) {
      box.appendChild(
        el(
          "span",
          "mini-tag mini-tag-danger",
          (lang === "ru" ? "Мимикрия: " : "Lookalike: ") + hostInfo.typosquatBrand
        )
      );
    }
  }

  function renderStoreResult(hostInfo, score, verdict, factors) {
    const lang = state.lang;
    document.getElementById("sc-res-host").textContent = hostInfo.hostname || "—";
    document.getElementById("sc-res-score").textContent = `${score.toFixed(1)} / 100`;

    const badge = document.getElementById("sc-res-badge");
    badge.textContent = VERDICT_LABELS[lang][verdict];
    badge.className = "badge " + (verdict === "BLOCK" ? "badge-block" : verdict === "REVIEW" ? "badge-review" : "badge-approve");

    const bar = document.getElementById("sc-res-bar");
    bar.style.width = `${score}%`;
    bar.className = "progress-fill " + (verdict === "BLOCK" ? "fill-block" : verdict === "REVIEW" ? "fill-review" : "fill-approve");

    const list = document.getElementById("sc-res-factors");
    clearNode(list);
    if (factors.length === 0) {
      list.appendChild(el("div", "empty-box", UI_TEXT[lang].scNoFactors));
    } else {
      for (const f of factors) {
        const card = el("div", "factor-item");
        const head = el("div", "factor-head");
        const left = el("div", "factor-left");
        left.appendChild(el("span", "source-tag", f.code));
        left.appendChild(el("span", "factor-title", lang === "ru" ? f.titleRu : f.titleEn));
        head.appendChild(left);
        head.appendChild(el("span", "factor-impact mono", `+${f.impact}`));
        card.appendChild(head);
        card.appendChild(el("p", "factor-desc", lang === "ru" ? f.descRu : f.descEn));
        list.appendChild(card);
      }
    }

    const stepsEl = document.getElementById("sc-res-steps");
    clearNode(stepsEl);
    const steps = getStoreNextSteps(verdict, lang);
    for (const s of steps) {
      stepsEl.appendChild(el("li", "", s));
    }
  }

  function getStoreNextSteps(verdict, lang) {
    if (verdict === "BLOCK") {
      return lang === "ru"
        ? [
            "Не вводите данные основной карты и не делайте P2P-переводы.",
            "Проверьте официальный домен бренда вручную через поисковую систему.",
            "Если уже перевели средства — немедленно заблокируйте карту в банке.",
          ]
        : [
            "Do not enter primary card credentials or send irreversible P2P/crypto transfers.",
            "Navigate to the brand's official domain manually via trusted bookmarks.",
            "If you already submitted card data, freeze the card with your issuer immediately.",
          ];
    }
    if (verdict === "REVIEW") {
      return lang === "ru"
        ? [
            "Проверьте ИНН/БИН продавца в государственном реестре юрлиц.",
            "Используйте виртуальную карту с лимитом на одну покупку и 3-D Secure.",
            "Изучите независимые отзывы старше 3 месяцев, а не отзывы на самом сайте.",
          ]
        : [
            "Verify the seller's legal registration ID in an official business registry.",
            "Pay only via a single-use virtual card with 3-D Secure enabled.",
            "Check independent reviews older than 90 days outside the merchant's site.",
          ];
    }
    return lang === "ru"
      ? [
          "Домен и платёжный сценарий соответствуют базовым критериям безопасности.",
          "Подтверждайте списание только после проверки суммы и мерчанта в SMS/Push от банка.",
        ]
      : [
          "Domain and checkout parameters match baseline trust criteria.",
          "Still verify the exact merchant name and amount in your bank's 3-DS prompt.",
        ];
  }

  /* ================= TAB 2: GUIDE ================= */
  const GUIDE_DATA = [
    {
      id: "marketplaces",
      tabRu: "Маркетплейсы",
      tabEn: "Marketplaces",
      titleRu: "Маркетплейсы (Wildberries, Ozon, Amazon, AliExpress)",
      titleEn: "Marketplaces (Wildberries, Ozon, Amazon, AliExpress)",
      descRu: "Главная угроза — фишинговые клоны в рекламе и увод оплаты в мессенджеры.",
      descEn: "Primary threats are lookalike phishing ads and off-platform payment links.",
      safeRu: [
        "Оплата проходит строго внутри официального приложения или точного домена.",
        "Есть история карточки товара с реальными фото покупателей и рейтингом продавца.",
        "Спор и возврат средств защищены эскроу-механизмом площадки.",
      ],
      safeEn: [
        "Checkout stays strictly inside the official app or exact verified domain.",
        "Listings show genuine buyer photo reviews and verified seller tenure.",
        "Disputes and refunds are covered by marketplace escrow protection.",
      ],
      redRu: [
        "Продавец просит перейти в WhatsApp/Telegram для «оформления скидки».",
        "Ссылка ведёт на домен с лишним дефисом, словом `-pay` или зоной `.xyz`/`.shop`.",
        "Товар продаётся вдвое дешевле рынка при условии 100% предоплаты по СБП/P2P.",
      ],
      redEn: [
        "Seller asks to move to WhatsApp/Telegram to claim an extra discount.",
        "URL contains hyphenated lookalike tokens like `-pay` or `.xyz`/`.shop`.",
        "Item is priced 50%+ below market requiring off-platform P2P prepayment.",
      ],
      checklistRu: [
        "Проверить точный домен в адресной строке (без punycode `xn--` и опечаток).",
        "Убедиться, что форма оплаты открывается на шлюзе маркетплейса, а не по внешней ссылке.",
        "Отклонить любые просьбы продавца оплатить доставку или бронь переводом на карту.",
        "Сравнить цену с 3–5 другими продавцами на той же площадке.",
      ],
      checklistEn: [
        "Verify exact domain spelling (no `xn--` punycode or brand typosquatting).",
        "Confirm checkout stays inside the official marketplace gateway.",
        "Refuse any request to pay delivery or deposit via direct card transfer.",
        "Benchmark listing price against 3–5 competing sellers on the platform.",
      ],
      rules: [
        { code: "GEO_MISMATCH", ru: "Фишинговый шлюз часто работает с иностранного IP, отличного от страны карты.", en: "Phishing checkouts often host on foreign IPs mismatched with card country." },
        { code: "NEW_DEVICE_FOREIGN_IP", ru: "Комбинация входа с нового устройства и несовпадающего IP усиливает скор.", en: "New device plus mismatched IP country elevates risk score." },
      ],
    },
    {
      id: "electronics",
      tabRu: "Электроника и техника",
      tabEn: "Electronics & Tech",
      titleRu: "Интернет-магазины электроники и смартфонов",
      titleEn: "Electronics & Smartphone Retailers",
      descRu: "Высокий средний чек делает технику любимой целью однодневных сайтов-приманок.",
      descEn: "High ticket sizes make electronics a prime target for non-delivery scam sites.",
      safeRu: [
        "Домен старше 1 года, указаны ИНН/ОГРН/БИН, адрес шоурума и городской телефон.",
        "Цена отличается от официального ритейла не более чем на 5–15%.",
        "Принимается оплата картой с 3-D Secure или оплата после осмотра IMEI.",
      ],
      safeEn: [
        "Domain older than 1 year with verifiable company ID and physical address.",
        "Pricing is within 5–15% of authorized retail benchmarks.",
        "Supports 3-D Secure card acquiring or payment after IMEI inspection.",
      ],
      redRu: [
        "Флагманские смартфоны и ноутбуки со скидкой 50–70% «по акции таможни».",
        "На сайте указан только обратный отсчёт таймера и форма перевода на карту.",
        "Реквизиты юрлица на сайте принадлежат закрытой или чужой компании.",
      ],
      redEn: [
        "Flagship phones or laptops discounted 50–70% under 'customs clearance'.",
        "Urgency countdown timers paired with P2P card-to-card transfer instructions.",
        "Published company registration belongs to an unrelated or dissolved business.",
      ],
      checklistRu: [
        "Пробить ИНН/БИН компании и сверить дату регистрации с заявленным опытом работы.",
        "Проверить возраст домена через WHOIS (опасно, если менее 30 дней).",
        "Убедиться в наличии гарантийного обслуживания в авторизованном СЦ.",
        "Не вносить предоплату за «растаможку» или «курьерскую бронь».",
      ],
      checklistEn: [
        "Look up the business tax ID and compare incorporation date with site claims.",
        "Check domain WHOIS registration age (high caution if under 30 days).",
        "Confirm warranty terms and serial/IMEI verification policy.",
        "Never prepay separate 'customs' or 'courier deposit' fees.",
      ],
      rules: [
        { code: "HIGH_AMOUNT_ANOMALY", ru: "Крупные чеки от $1200+ получают повышенный базовый вес риска.", en: "High-ticket transactions ($1200+) trigger amount anomaly scoring." },
        { code: "NIGHT_HIGH_TICKET", ru: "Крупные списания в ночные часы (00:00–05:00) проверяются строже.", en: "High-ticket purchases during 00:00–05:00 receive extra scrutiny." },
      ],
    },
    {
      id: "digital_goods",
      tabRu: "Цифровые товары и игры",
      tabEn: "Digital Goods & Gaming",
      titleRu: "Цифровые ключи, подписки и игровой донат",
      titleEn: "Digital Keys, Subscriptions & Gaming Top-Ups",
      descRu: "Мгновенная доставка цифрового товара привлекает кардинг и подставные витрины.",
      descEn: "Instant fulfillment makes digital goods vulnerable to card testing and fake key shops.",
      safeRu: [
        "Магазин является официальным дистрибьютором или работает через проверенный агрегатор.",
        "Есть чёткие условия замены невалидного ключа и публичная служба поддержки.",
        "Регион активации ключа (RU/KZ/Global) указан явно до оплаты.",
      ],
      safeEn: [
        "Store is an authorized distributor or operates via a vetted payment aggregator.",
        "Clear replacement policy for invalid keys and responsive support tickets.",
        "Activation region restrictions are explicitly disclosed prior to checkout.",
      ],
      redRu: [
        "Оплата только в криптовалюте или пополнение через сомнительные P2P-боты.",
        "Регистрация на сайте проходит без подтверждения почты или с одноразовым email.",
        "Обещание подарочных карт номиналом $100 за $25.",
      ],
      redEn: [
        "Crypto-only checkout or unverified P2P top-up bots.",
        "Account signup permits disposable emails with no verification.",
        "Gift cards advertised at 60–75% below face value.",
      ],
      checklistRu: [
        "Проверить магазин в списке официальных партнёров издателя.",
        "Использовать отдельную виртуальную карту без привязки к основному счёту.",
        "Сохранить скриншот лота с регионом активации и чек транзакции.",
      ],
      checklistEn: [
        "Verify seller on the publisher's authorized reseller list.",
        "Use an isolated virtual card with a strict spend cap.",
        "Save screenshots of region terms and payment confirmation.",
      ],
      rules: [
        { code: "VELOCITY_SPIKE", ru: "Серия из 2–4+ попыток оплаты за 10 минут блокируется как перебор карт.", en: "2–4+ payment attempts within 10 minutes trigger card-testing velocity block." },
        { code: "DISPOSABLE_EMAIL", ru: "Временные домены почты (tempmail, mailinator) автоматически добавляют риск.", en: "Disposable email domains automatically add rule penalty points." },
        { code: "NEW_ACCOUNT_HIGH_RISK", ru: "Новый аккаунт (<= 7 дней) в категории digital_goods повышает риск.", en: "Fresh accounts (<= 7 days) buying digital_goods trigger elevated scrutiny." },
      ],
    },
    {
      id: "social_commerce",
      tabRu: "Instagram / Telegram",
      tabEn: "Social Commerce",
      titleRu: "Магазины в Instagram, TikTok и Telegram-каналах",
      titleEn: "Instagram, TikTok & Telegram Storefronts",
      descRu: "Отсутствие встроенного эквайринга переносит весь риск недоставки на покупателя.",
      descEn: "Lack of native escrow shifts non-delivery risk directly onto buyers.",
      safeRu: [
        "У аккаунта есть привязанный официальный сайт с онлайн-кассой и чеком.",
        "Отзывы представлены живыми отметками реальных профилей, а не скриншотами переписок.",
        "Доступна оплата при получении (наложенный платёж / курьер с осмотром).",
      ],
      safeEn: [
        "Profile links to an official website with registered fiscal receipt issuing.",
        "Reviews feature real tagged buyer profiles rather than cropped chat screenshots.",
        "Cash-on-delivery or inspect-before-pay courier option is available.",
      ],
      redRu: [
        "Массовая смена старых названий аккаунта (видно в разделе «Информация об аккаунте»).",
        "Закрытые комментарии под всеми публикациями и требование 100% предоплаты на карту.",
        "Торопят с переводом фразами «последний размер, бронь только 15 минут».",
      ],
      redEn: [
        "Frequent past username changes visible in profile history.",
        "Comments disabled on all posts alongside 100% P2P prepayment demands.",
        "High-pressure urgency ('last item, transfer within 15 minutes').",
      ],
      checklistRu: [
        "Проверить историю переименований профиля и дату создания первой публикации.",
        "Сделать обратный поиск по фото товара (часто воруют снимки у реальных брендов).",
        "Отказаться от предоплаты, если продавец не готов отправить с описью вложения.",
      ],
      checklistEn: [
        "Inspect account username change history and earliest post dates.",
        "Run reverse image search on product photos to detect stolen catalog imagery.",
        "Decline prepayment if seller refuses inspectable delivery.",
      ],
      rules: [
        { code: "DISPOSABLE_EMAIL", ru: "При отсутствии корпоративного домена проверяется надёжность email.", en: "Evaluates email domain reputation when no corporate identity exists." },
        { code: "GEO_MISMATCH", ru: "Несовпадение ГЕО получателя платежа и заявленного города доставки.", en: "Flags divergence between payment recipient country and claimed store location." },
      ],
    },
    {
      id: "crypto_p2p",
      tabRu: "Крипто и P2P",
      tabEn: "Crypto & P2P",
      titleRu: "Криптообменники, P2P-площадки и цифровые активы",
      titleEn: "Crypto Exchanges, OTC Desks & P2P Platforms",
      descRu: "Невозвратные транзакции и высокий риск треугольного P2P-фрода.",
      descEn: "Irreversible settlement and elevated exposure to triangular P2P fraud.",
      safeRu: [
        "Сервис присутствует на проверенных мониторингах с многолетним депозитом и репутацией.",
        "В P2P-сделке ФИО отправителя/получателя строго совпадает с верифицированным аккаунтом.",
        "Протокол HTTPS, двухфакторная аутентификация и прозрачные комиссии до создания заявки.",
      ],
      safeEn: [
        "Listed on established exchange monitors with multi-year track record.",
        "P2P counterparty bank name strictly matches their KYC-verified profile.",
        "Enforces HTTPS, 2FA, and transparent fee breakdown before order lock.",
      ],
      redRu: [
        "Курс обмена выгоднее биржевого на 5–15% («арбитражная связка из Telegram»).",
        "Просят перевести деньги третьему лицу или указать чужой комментарий к платежу.",
        "Подмена домена через punycode или работа обменника с прямого IP-адреса.",
      ],
      redEn: [
        "Exchange rate beats spot market by 5–15% ('guaranteed arbitrage script').",
        "Asks to pay a third-party bank account not matching the verified trader.",
        "Lookalike punycode domain or direct IP endpoint.",
      ],
      checklistRu: [
        "Убедиться, что сделка идёт внутри эскроу биржи, а не в личных сообщениях.",
        "Проверить совпадение реквизитов контрагента с профилем KYC.",
        "Начинать первую операцию с минимальной тестовой суммы.",
      ],
      checklistEn: [
        "Keep the entire order inside platform escrow, never move to external chats.",
        "Confirm bank recipient details match the KYC-verified counterparty.",
        "Run a minimal test amount before executing larger transfers.",
      ],
      rules: [
        { code: "NEW_ACCOUNT_HIGH_RISK", ru: "Аккаунты младше 7 дней в категории crypto_exchange сразу попадают под правило.", en: "Accounts <= 7 days old in crypto_exchange trigger immediate risk weight." },
        { code: "NIGHT_HIGH_TICKET", ru: "Ночной крупный крипто-платёж даёт дополнительный сигнал фрода.", en: "Nighttime high-value crypto orders add rule penalty." },
        { code: "HIGH_AMOUNT_ANOMALY", ru: "Операции от $1200+ автоматически увеличивают риск-скор.", en: "Orders >= $1200 automatically elevate the rule score." },
      ],
    },
    {
      id: "crossborder_saas",
      tabRu: "Бутики и SaaS",
      tabEn: "Cross-Border & SaaS",
      titleRu: "Зарубежные интернет-магазины, бренды и SaaS-сервисы",
      titleEn: "Cross-Border Boutiques & SaaS Subscriptions",
      descRu: "Трансграничные покупки требуют контроля автосписаний, валютной конвертации и адреса.",
      descEn: "Cross-border payments require monitoring recurring billing, FX markup, and domain trust.",
      safeRu: [
        "Понятная страница управления подпиской и отменой автопродления в 1–2 клика.",
        "Указаны юридический адрес компании, политика возврата (Refund Policy) и VAT/налоги.",
        "Оплата проходит через известные международные шлюзы (Stripe, Adyen, Paddle).",
      ],
      safeEn: [
        "Clear self-serve subscription management and 1-click cancellation.",
        "Published company address, refund policy, and explicit tax/VAT breakdown.",
        "Checkout powered by reputable global processors (Stripe, Adyen, Paddle).",
      ],
      redRu: [
        "Пробный период за $1, скрывающий ежемесячное списание $79 мелким шрифтом.",
        "Дизайн бутика скопирован у люксового бренда, а домен зарегистрирован неделю назад.",
        "Несоответствие валюты счёта и страны, указанной в контактах компании.",
      ],
      redEn: [
        "$1 trial hiding an $79/month recurring subscription in fine print.",
        "Luxury boutique template cloned onto a 1-week-old domain.",
        "Billing currency and legal entity country conflict with claimed origin.",
      ],
      checklistRu: [
        "Использовать виртуальную карту с ежемесячным лимитом для новых SaaS-триалов.",
        "Прочитать условия отмены подписки и возврата (Refund Policy) до привязки карты.",
        "Проверить реальную стоимость доставки и таможенных пошлин для зарубежных заказов.",
      ],
      checklistEn: [
        "Use a virtual card with a monthly spend cap for unfamiliar SaaS trials.",
        "Review cancellation and refund policy before authorizing recurring billing.",
        "Confirm international shipping fees and import duties prior to checkout.",
      ],
      rules: [
        { code: "GEO_MISMATCH", ru: "Оценивает расхождение между страной карты и IP покупателя (включая VPN).", en: "Measures card country vs shopper IP divergence (including VPN anomalies)." },
        { code: "NEW_DEVICE_FOREIGN_IP", ru: "Покупка с нового устройства из зарубежной сети повышает вероятность ручной проверки.", en: "New device from a foreign IP network raises likelihood of REVIEW." },
      ],
    },
  ];

  function renderGuideCategories() {
    const container = document.getElementById("guide-categories");
    clearNode(container);
    const lang = state.lang;
    for (const cat of GUIDE_DATA) {
      const btn = el(
        "button",
        "cat-pill" + (cat.id === state.activeGuideCat ? " is-active" : ""),
        lang === "ru" ? cat.tabRu : cat.tabEn
      );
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
    for (const item of lang === "ru" ? cat.safeRu : cat.safeEn) {
      safeList.appendChild(el("li", "", item));
    }

    const redList = document.getElementById("guide-red-list");
    clearNode(redList);
    for (const item of lang === "ru" ? cat.redRu : cat.redEn) {
      redList.appendChild(el("li", "", item));
    }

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
        saveChecklist();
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

  /* ================= TAB 3: LIVE RISK SCORER ================= */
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
      data: {
        amount: "84.50",
        currency: "USD",
        category: "retail",
        email: "claire.bennett@gmail.com",
        cardCountry: "US",
        ip: "172.58.12.44",
        ipCountry: "US",
        age: "420",
        hour: "14",
        velocity: "0",
        newDevice: false,
      },
    },
    {
      id: "geo_dev",
      ru: "2. Чужой IP + новое устройство",
      en: "2. Geo Mismatch + New Device",
      data: {
        amount: "620.00",
        currency: "USD",
        category: "electronics",
        email: "m.kuznetsov@yandex.ru",
        cardCountry: "KZ",
        ip: "185.220.101.14",
        ipCountry: "DE",
        age: "45",
        hour: "16",
        velocity: "1",
        newDevice: true,
      },
    },
    {
      id: "velocity",
      ru: "3. Атака подбором карт",
      en: "3. Velocity Card Testing",
      data: {
        amount: "240.00",
        currency: "USD",
        category: "digital_goods",
        email: "cardtest88@mailinator.com",
        cardCountry: "GB",
        ip: "91.198.174.192",
        ipCountry: "NL",
        age: "2",
        hour: "11",
        velocity: "5",
        newDevice: true,
      },
    },
    {
      id: "crypto_night",
      ru: "4. Крупный крипто-платёж ночью",
      en: "4. High-Ticket Crypto Night",
      data: {
        amount: "2450.00",
        currency: "USD",
        category: "crypto_exchange",
        email: "fastdrop@tempmail.com",
        cardCountry: "US",
        ip: "45.134.26.78",
        ipCountry: "RU",
        age: "1",
        hour: "3",
        velocity: "2",
        newDevice: true,
      },
    },
  ];

  const CURRENCY_RATES = {
    USD: 1.0,
    EUR: 1.08,
    GBP: 1.27,
    KZT: 0.0021,
    RUB: 0.011,
    KGS: 0.0115,
  };

  const HIGH_RISK_CATS = ["crypto_exchange", "digital_goods", "electronics", "gaming"];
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

  function isDisposableEmail(email) {
    const idx = email.indexOf("@");
    if (idx === -1) return false;
    const domain = email.slice(idx + 1).trim().toLowerCase();
    return DISPOSABLE_DOMAINS.includes(domain);
  }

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

    // 7 deterministic VeriFlow rules
    const ruleReasons = [];
    let ruleScore = 0;

    if (geoMismatch) {
      ruleScore += 25;
      ruleReasons.push({
        source: "RULE",
        impact: 25,
        titleRu: "Несовпадение ГЕО (карта / IP)",
        titleEn: "Card & IP Geo Mismatch",
        descRu: `Страна карты (${cardCountry}) отличается от страны IP (${ipCountry}).`,
        descEn: `Card country (${cardCountry}) differs from IP country (${ipCountry}).`,
      });
    }
    if (velocity >= 2) {
      const impact = velocity >= 4 ? 50 : 35;
      ruleScore += impact;
      ruleReasons.push({
        source: "RULE",
        impact,
        titleRu: "Всплеск частоты операций (Velocity)",
        titleEn: "Velocity Spike (10m Window)",
        descRu: `Зафиксировано ${velocity} операций за 10 минут (порог >= 2).`,
        descEn: `${velocity} attempts within 10 minutes exceeded velocity threshold.`,
      });
    }
    if (amountUsd >= 1200) {
      ruleScore += 25;
      ruleReasons.push({
        source: "RULE",
        impact: 25,
        titleRu: "Аномально высокая сумма",
        titleEn: "High Amount Anomaly",
        descRu: `Эквивалент $${amountUsd.toFixed(2)} USD превышает порог $1200.`,
        descEn: `Transaction value $${amountUsd.toFixed(2)} USD exceeds $1200 threshold.`,
      });
    }
    if (accountAge <= 7 && isHighRiskCat) {
      ruleScore += 20;
      ruleReasons.push({
        source: "RULE",
        impact: 20,
        titleRu: "Новый аккаунт в рисковой категории",
        titleEn: "New Account in High-Risk Category",
        descRu: `Возраст аккаунта ${accountAge} дн. в категории ${category}.`,
        descEn: `Account age (${accountAge}d) purchasing in ${category}.`,
      });
    }
    if (isNewDevice && geoMismatch) {
      ruleScore += 20;
      ruleReasons.push({
        source: "RULE",
        impact: 20,
        titleRu: "Новое устройство с зарубежного IP",
        titleEn: "New Device on Foreign IP",
        descRu: "Одновременное появление нового устройства и несовпадения ГЕО.",
        descEn: "First-seen device combined with cross-border IP mismatch.",
      });
    }
    if (disposableEmail) {
      ruleScore += 20;
      ruleReasons.push({
        source: "RULE",
        impact: 20,
        titleRu: "Одноразовый email-адрес",
        titleEn: "Disposable Email Domain",
        descRu: "Почтовый домен относится к сервисам временной почты.",
        descEn: "Customer email belongs to a known disposable inbox provider.",
      });
    }
    if (isNight && amountUsd >= 400) {
      ruleScore += 15;
      ruleReasons.push({
        source: "RULE",
        impact: 15,
        titleRu: "Крупная ночная транзакция",
        titleEn: "Nighttime High-Ticket Purchase",
        descRu: `Операция в ${hour}:00 на сумму $${amountUsd.toFixed(2)} USD.`,
        descEn: `Purchase at ${hour}:00 UTC for $${amountUsd.toFixed(2)} USD.`,
      });
    }
    ruleScore = Math.min(100, ruleScore);

    // Client-side calibrated 8-feature logistic/stump ML ensemble mirror
    const mlContribs = [
      {
        val: geoMismatch ? 1.35 : -0.35,
        titleRu: "ML: Сетевое отклонение (ГЕО)",
        titleEn: "ML: Network Geo Divergence",
        descRu: "Ансамбль выделил географическую аномалию между эмитентом и IP.",
        descEn: "Ensemble detected elevated probability from card-to-IP country gap.",
      },
      {
        val: velocity >= 3 ? 1.65 : velocity >= 1 ? 0.45 : -0.4,
        titleRu: "ML: Паттерн серийной активности",
        titleEn: "ML: Burst Velocity Pattern",
        descRu: "Частота попыток в 10-минутном окне сдвигает скор в зону риска.",
        descEn: "10-minute transaction burst shifts stump ensemble toward fraud.",
      },
      {
        val: amountUsd >= 1000 ? 0.95 : amountUsd >= 400 ? 0.35 : -0.25,
        titleRu: "ML: Размер чека относительно профиля",
        titleEn: "ML: Ticket Size Deviation",
        descRu: "Сумма операции в USD повышает взвешенный логит модели.",
        descEn: "Normalized USD amount increases blended logistic regression score.",
      },
      {
        val: accountAge <= 7 ? 0.9 : accountAge <= 30 ? 0.3 : -0.45,
        titleRu: "ML: Недостаточная история аккаунта",
        titleEn: "ML: Thin Account Tenure",
        descRu: "Малый возраст учётной записи коррелирует с риском возвратов.",
        descEn: "Short account tenure raises predicted fraud probability.",
      },
      {
        val: (isNewDevice ? 0.55 : -0.2) + (isHighRiskCat ? 0.45 : -0.15) + (disposableEmail ? 0.85 : 0) + (isNight ? 0.35 : 0),
        titleRu: "ML: Поведенческий и почтовый профиль",
        titleEn: "ML: Device, Category & Email Signal",
        descRu: "Совокупность признака нового устройства, категории, ночного часа и домена email.",
        descEn: "Combined contribution of new device, vertical, night hour, and email domain.",
      },
    ];

    const logit = mlContribs.reduce((acc, c) => acc + c.val, -1.35);
    const mlProb = 1 / (1 + Math.exp(-logit));
    const mlScore = Math.min(100, Math.max(0, mlProb * 100));

    const mlReasons = mlContribs
      .filter((c) => c.val > 0.25)
      .sort((a, b) => b.val - a.val)
      .slice(0, 2)
      .map((c) => ({
        source: "ML",
        impact: Number((c.val * 14.5).toFixed(1)),
        titleRu: c.titleRu,
        titleEn: c.titleEn,
        descRu: c.descRu,
        descEn: c.descEn,
      }));

    // Exact VeriFlow blend & critical floor from backend/src/engine/scorer.rs
    const mlWeight = 0.55;
    const ruleWeight = 0.45;
    const reviewThreshold = 35;
    const blockThreshold = 70;

    const rawScore = Math.min(100, Math.max(0, mlScore * mlWeight + ruleScore * ruleWeight));
    const riskScore =
      ruleScore >= 75 || mlScore >= 88
        ? Math.min(100, Math.max(rawScore, blockThreshold))
        : rawScore;

    const verdict = riskScore >= blockThreshold ? "BLOCK" : riskScore >= reviewThreshold ? "REVIEW" : "APPROVE";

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
    badge.textContent = VERDICT_LABELS[lang][res.verdict];
    badge.className = "badge " + (res.verdict === "BLOCK" ? "badge-block" : res.verdict === "REVIEW" ? "badge-review" : "badge-approve");

    const bar = document.getElementById("tx-res-bar");
    bar.style.width = `${res.riskScore}%`;
    bar.className = "progress-fill " + (res.verdict === "BLOCK" ? "fill-block" : res.verdict === "REVIEW" ? "fill-review" : "fill-approve");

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
    statusPill.className = "status-pill mono";

    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 2000);
    try {
      const resp = await fetch("http://127.0.0.1:8000/api/v1/network/ip", {
        signal: controller.signal,
      });
      clearTimeout(timer);
      if (!resp.ok) throw new Error("HTTP " + resp.status);
      const data = await resp.json();
      state.backendConnected = true;
      state.backendIp = {
        ip: String(data.ip || "127.0.0.1"),
        country_code: String(data.country_code || "LOCAL"),
      };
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

  /* ================= TAB 4: ARCHITECTURE & TEAM ================= */
  const STACK_ROWS = [
    {
      layerRu: "Backend API",
      layerEn: "Backend API",
      tech: "Rust · Axum 0.7 · Tokio · Tower-HTTP CORS",
    },
    {
      layerRu: "TLS и сеть",
      layerEn: "TLS & Networking",
      tech: "Reqwest 0.12 · Rustls-TLS (zero OpenSSL / zero C deps)",
    },
    {
      layerRu: "ML + Rule Engine",
      layerEn: "ML + Rule Engine",
      tech: "24 Decision Stumps + Logistic Regression · 7 Rules · < 1 ms",
    },
    {
      layerRu: "Frontend SPA",
      layerEn: "Frontend SPA",
      tech: "Leptos 0.6 (CSR) · WebAssembly · Tailwind CSS",
    },
    {
      layerRu: "Auth и БД",
      layerEn: "Auth & Database",
      tech: "Firebase Identity Toolkit REST · Cloud Firestore REST v1",
    },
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

  /* ================= POPULATE SELECTS & PRESETS ================= */
  function populateSelect(selectId, options) {
    const select = document.getElementById(selectId);
    const prev = select.value;
    clearNode(select);
    const lang = state.lang;
    for (const opt of options) {
      const o = document.createElement("option");
      o.value = opt.value;
      o.textContent = lang === "ru" ? opt.ru : opt.en;
      select.appendChild(o);
    }
    if (prev && options.some((o) => o.value === prev)) {
      select.value = prev;
    }
  }

  function renderStorePresets() {
    const container = document.getElementById("store-presets");
    clearNode(container);
    const lang = state.lang;
    for (const preset of STORE_PRESETS) {
      const btn = el("button", "preset-btn", lang === "ru" ? preset.ru : preset.en);
      btn.type = "button";
      btn.addEventListener("click", () => {
        document.getElementById("sc-url").value = preset.data.url;
        document.getElementById("sc-category").value = preset.data.category;
        document.getElementById("sc-age").value = preset.data.age;
        document.getElementById("sc-payment").value = preset.data.payment;
        document.getElementById("sc-price").value = preset.data.price;
        document.getElementById("sc-legal").value = preset.data.legal;
        document.getElementById("sc-geo").value = preset.data.geo;
        evaluateStore();
      });
      container.appendChild(btn);
    }
  }

  function renderTxPresets() {
    const container = document.getElementById("tx-presets");
    clearNode(container);
    const lang = state.lang;
    for (const preset of TX_PRESETS) {
      const btn = el("button", "preset-btn", lang === "ru" ? preset.ru : preset.en);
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

    populateSelect("sc-category", STORE_OPTIONS.category);
    populateSelect("sc-age", STORE_OPTIONS.age);
    populateSelect("sc-payment", STORE_OPTIONS.payment);
    populateSelect("sc-price", STORE_OPTIONS.price);
    populateSelect("sc-legal", STORE_OPTIONS.legal);
    populateSelect("sc-geo", STORE_OPTIONS.geo);
    populateSelect("tx-category", TX_CATEGORIES);

    renderStorePresets();
    renderTxPresets();
    renderGuideCategories();
    renderGuideContent();
    renderArchAndTeam();
    evaluateStore();
    scoreTransactionClientSide();
  }

  function switchTab(tabId) {
    state.activeTab = tabId;
    document.querySelectorAll(".nav-tab").forEach((btn) => {
      btn.classList.toggle("is-active", btn.getAttribute("data-tab") === tabId);
    });
    document.querySelectorAll(".tab-panel").forEach((panel) => {
      panel.classList.toggle("is-active", panel.id === "panel-" + tabId);
    });
  }

  function init() {
    document.querySelectorAll(".nav-tab").forEach((btn) => {
      btn.addEventListener("click", () => switchTab(btn.getAttribute("data-tab")));
    });

    document.querySelectorAll(".lang-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        const nextLang = btn.getAttribute("data-lang") === "en" ? "en" : "ru";
        state.lang = nextLang;
        saveLang(nextLang);
        applyTranslations();
      });
    });

    document.getElementById("store-checker-form").addEventListener("submit", (e) => {
      e.preventDefault();
      evaluateStore();
    });

    document.getElementById("sc-url").addEventListener("input", evaluateStore);
    ["sc-category", "sc-age", "sc-payment", "sc-price", "sc-legal", "sc-geo"].forEach((id) => {
      document.getElementById(id).addEventListener("change", evaluateStore);
    });

    document.getElementById("guide-reset-btn").addEventListener("click", () => {
      delete state.checklist[state.activeGuideCat];
      saveChecklist();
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

    applyTranslations();
  }

  document.addEventListener("DOMContentLoaded", init);
})();
