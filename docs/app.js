(function () {
  "use strict";

  const LANG_KEY = "veriflow_docs_lang";
  const ROLE_SESSION_KEY = "veriflow_docs_visit_role";
  const CHECKLIST_KEY = "veriflow_docs_checklist";
  const HISTORY_KEY = "veriflow_docs_buyer_history";
  const COMPLAINTS_KEY = "veriflow_docs_complaints";

  const SVG_NS = "http://www.w3.org/2000/svg";

  const state = {
    lang: loadLang(),
    role: loadVisitRole(),
    buyerTab: "buyer-home",
    sellerTab: "seller-overview",
    platform: "instagram",
    detailsOpen: false,
    activeResultTab: "overview",
    activeGuideCat: "marketplaces",
    checklist: loadJson(CHECKLIST_KEY, {}),
    history: loadJson(HISTORY_KEY, []),
    complaints: loadJson(COMPLAINTS_KEY, {
      "tech_discount_kg": 3,
      "apple-iphone-sale.xyz": 5,
      "w1ldberries-pay.xyz": 4,
    }),
    currentReport: null,
    orders: createSeedOrders(),
    selectedOrderId: "#10482",
    txFilter: "ALL",
    txSearch: "",
    txPeriod: "all",
    txAmountFilter: "all",
    txRiskFilter: "all",
    txPage: 1,
    sellerSettings: {
      checkAll: true,
      autoBlock: true,
      mediumReview: true,
      blockThreshold: 80,
      providerConnected: false,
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
    auditLogs: [
      { time: "14:12:04", module: "seller_overview", action: "load_queue", details: "Loaded 8 demo KGS orders" },
      { time: "14:14:21", module: "seller_manual", action: "flag_review", details: "Order #10482 flagged (84% risk)" },
      { time: "14:16:09", module: "ip_guard", action: "trusted_ip_check", details: "Verified session IP 194.152.38.14 (KG)" },
    ],
    backendConnected: false,
    backendIp: null,
    trustedIps: ["194.152.38.14", "172.58.12.44"],
    activeChallenge: null,
  };

  function createSeedOrders() {
    return [
      {
        id: "#10482",
        date: "14 дек",
        dateEn: "14 Dec",
        isToday: true,
        customer: "akyl@mail.com",
        city: "г. Бишкек",
        items: 3,
        amount: 12900,
        currency: "сом",
        paymentMethod: "Банковская карта",
        paymentMethodEn: "Bank Card",
        cardCountry: "KG",
        ip: "185.220.101.14",
        ipCountry: "KZ",
        isNewDevice: true,
        failedAttempts: 3,
        risk: 84,
        mlScore: 81.2,
        ruleScore: 87.5,
        status: "REVIEW",
        signalsRu: ["Новый IP (KZ)", "Новое устройство", "3 неудачные попытки"],
        signalsEn: ["Foreign IP (KZ)", "New Device", "3 Failed Attempts"],
        reasons: [
          { source: "RULE", impact: 25, ru: "Несовпадение ГЕО: карта KG, IP из KZ", en: "Geo Mismatch: KG card on KZ IP" },
          { source: "RULE", impact: 35, ru: "Всплеск попыток оплаты: 3 неудачные попытки за 10 мин", en: "Velocity spike: 3 failed attempts in 10m" },
          { source: "RULE", impact: 20, ru: "Новое устройство с зарубежного IP", en: "New device on foreign IP" },
          { source: "ML", impact: 24, ru: "ML: высокий риск по профилю устройства и времени", en: "ML: elevated device & hour probability" },
        ],
      },
      {
        id: "#10470",
        date: "14 дек",
        dateEn: "14 Dec",
        isToday: true,
        customer: "nurlan.t@inbox.ru",
        city: "г. Бишкек",
        items: 1,
        amount: 7490,
        currency: "сом",
        paymentMethod: "Банковская карта",
        paymentMethodEn: "Bank Card",
        cardCountry: "KG",
        ip: "45.134.26.78",
        ipCountry: "RU",
        isNewDevice: true,
        failedAttempts: 2,
        risk: 86,
        mlScore: 83.0,
        ruleScore: 90.0,
        status: "BLOCK",
        signalsRu: ["Чужой IP (RU)", "Ночной чек", "Повторные ошибки"],
        signalsEn: ["Foreign IP (RU)", "Night Order", "Repeat Failures"],
        reasons: [
          { source: "RULE", impact: 35, ru: "Серия неудачных попыток оплаты (velocity)", en: "Repeated card payment failures" },
          { source: "RULE", impact: 25, ru: "Несовпадение страны карты и IP", en: "Card vs IP country mismatch" },
        ],
      },
      {
        id: "#10463",
        date: "13 дек",
        dateEn: "13 Dec",
        isToday: false,
        customer: "aizada.k@gmail.com",
        city: "г. Бишкек",
        items: 2,
        amount: 18200,
        currency: "сом",
        paymentMethod: "Банковская карта",
        paymentMethodEn: "Bank Card",
        cardCountry: "KG",
        ip: "194.152.38.90",
        ipCountry: "KG",
        isNewDevice: true,
        failedAttempts: 1,
        risk: 58,
        mlScore: 54.0,
        ruleScore: 63.0,
        status: "REVIEW",
        signalsRu: ["Высокий чек", "Новое устройство"],
        signalsEn: ["High Ticket", "New Device"],
        reasons: [
          { source: "RULE", impact: 25, ru: "Сумма заказа выше среднего чека магазина", en: "Order amount above store baseline" },
          { source: "ML", impact: 18, ru: "ML: первое оформление с нового устройства", en: "ML: first checkout on new device" },
        ],
      },
      {
        id: "#10459",
        date: "13 дек",
        dateEn: "13 Dec",
        isToday: false,
        customer: "meerim.s@gmail.com",
        city: "г. Ош",
        items: 1,
        amount: 3200,
        currency: "сом",
        paymentMethod: "Банковская карта",
        paymentMethodEn: "Bank Card",
        cardCountry: "KG",
        ip: "194.152.38.14",
        ipCountry: "KG",
        isNewDevice: false,
        failedAttempts: 0,
        risk: 11,
        mlScore: 14.0,
        ruleScore: 0.0,
        status: "APPROVE",
        signalsRu: ["Доверенный профиль"],
        signalsEn: ["Trusted Profile"],
        reasons: [],
      },
      {
        id: "#10451",
        date: "12 дек",
        dateEn: "12 Dec",
        isToday: false,
        customer: "timur.b@mail.ru",
        city: "г. Бишкек",
        items: 2,
        amount: 5600,
        currency: "сом",
        paymentMethod: "Банковская карта",
        paymentMethodEn: "Bank Card",
        cardCountry: "KG",
        ip: "194.152.39.11",
        ipCountry: "KG",
        isNewDevice: false,
        failedAttempts: 0,
        risk: 15,
        mlScore: 18.0,
        ruleScore: 0.0,
        status: "APPROVE",
        signalsRu: ["ГЕО совпадает"],
        signalsEn: ["Geo Match"],
        reasons: [],
      },
      {
        id: "#10447",
        date: "11 дек",
        dateEn: "11 Dec",
        isToday: false,
        customer: "fastdrop@tempmail.com",
        city: "г. Бишкек",
        items: 4,
        amount: 24500,
        currency: "сом",
        paymentMethod: "Банковская карта",
        paymentMethodEn: "Bank Card",
        cardCountry: "US",
        ip: "91.198.174.192",
        ipCountry: "NL",
        isNewDevice: true,
        failedAttempts: 4,
        risk: 94,
        mlScore: 91.5,
        ruleScore: 97.0,
        status: "BLOCK",
        signalsRu: ["Временный email", "ГЕО-разрыв", "4 ошибки оплаты"],
        signalsEn: ["Disposable Email", "Geo Mismatch", "4 Failed Attempts"],
        reasons: [
          { source: "RULE", impact: 50, ru: "Массовый подбор карт (4 попытки)", en: "Burst card testing (4 attempts)" },
          { source: "RULE", impact: 20, ru: "Одноразовый email tempmail.com", en: "Disposable email tempmail.com" },
        ],
      },
      {
        id: "#10440",
        date: "10 дек",
        dateEn: "10 Dec",
        isToday: false,
        customer: "asel.m@gmail.com",
        city: "г. Каракол",
        items: 1,
        amount: 2800,
        currency: "сом",
        paymentMethod: "Банковская карта",
        paymentMethodEn: "Bank Card",
        cardCountry: "KG",
        ip: "194.152.38.22",
        ipCountry: "KG",
        isNewDevice: false,
        failedAttempts: 0,
        risk: 9,
        mlScore: 11.0,
        ruleScore: 0.0,
        status: "APPROVE",
        signalsRu: ["Чистый заказ"],
        signalsEn: ["Clean Order"],
        reasons: [],
      },
    ];
  }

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
    renderSellerAnalytics();
  }

  /* ================= SVG ICONS & ILLUSTRATIONS ================= */
  function createShieldCheckSvg(size, strokeColor) {
    const svg = svgEl("svg", { width: size, height: size, viewBox: "0 0 24 24", fill: "none" });
    svg.appendChild(
      svgEl("path", {
        d: "M12 2.5L4.5 5.8V11.8C4.5 16.5 7.7 20.6 12 22C16.3 20.6 19.5 16.5 19.5 11.8V5.8L12 2.5Z",
        stroke: strokeColor,
        "stroke-width": "2",
        "stroke-linejoin": "round",
      })
    );
    svg.appendChild(
      svgEl("path", {
        d: "M8.8 12.2L11 14.4L15.4 9.8",
        stroke: strokeColor,
        "stroke-width": "2",
        "stroke-linecap": "round",
        "stroke-linejoin": "round",
      })
    );
    return svg;
  }

  function createBellSvg() {
    const svg = svgEl("svg", { width: 16, height: 16, viewBox: "0 0 24 24", fill: "none" });
    svg.appendChild(
      svgEl("path", {
        d: "M15 17H5L6.4 15.6C6.8 15.2 7 14.7 7 14.1V10C7 7.2 9.2 5 12 5C14.8 5 17 7.2 17 10V14.1C17 14.7 17.2 15.2 17.6 15.6L19 17H15ZM10 19C10.5 19.9 11.2 20.5 12 20.5C12.8 20.5 13.5 19.9 14 19",
        stroke: "#544D4F",
        "stroke-width": "1.8",
        "stroke-linecap": "round",
        "stroke-linejoin": "round",
      })
    );
    return svg;
  }

  function createHandbagSvg(size) {
    const svg = svgEl("svg", { width: size, height: size, viewBox: "0 0 64 64", fill: "none" });
    svg.appendChild(
      svgEl("path", {
        d: "M22 22V17C22 11.5 26.5 7 32 7C37.5 7 42 11.5 42 17V22",
        stroke: "#6B242B",
        "stroke-width": "3.5",
        "stroke-linecap": "round",
      })
    );
    svg.appendChild(
      svgEl("rect", {
        x: "12",
        y: "22",
        width: "40",
        height: "32",
        rx: "8",
        fill: "#8D3D43",
        stroke: "#6B242B",
        "stroke-width": "2.5",
      })
    );
    svg.appendChild(
      svgEl("path", {
        d: "M12 31C20 35 44 35 52 31",
        stroke: "#FAF8F7",
        "stroke-width": "2",
        "stroke-linecap": "round",
      })
    );
    svg.appendChild(svgEl("circle", { cx: "32", cy: "34", r: "3", fill: "#FAF8F7" }));
    return svg;
  }

  function createCrownSvg() {
    const svg = svgEl("svg", { width: 22, height: 22, viewBox: "0 0 24 24", fill: "none" });
    svg.appendChild(
      svgEl("path", {
        d: "M3 18L4.5 7L9.5 11.5L12 5L14.5 11.5L19.5 7L21 18H3Z",
        stroke: "#FAF8F7",
        "stroke-width": "1.8",
        "stroke-linejoin": "round",
      })
    );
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

  /* ================= I18N TEXTS ================= */
  const UI_TEXT = {
    ru: {
      pageTitle: "VeriFlow — AntiFraud & AI Anti-Fraud",
      gwBrandSub: "Двухконтурная система безопасности",
      gwPill: "Двойная защита сделок",
      gwTitle: "Выберите режим работы в VeriFlow",
      gwSubtitle: "Проверка магазинов и соцсетей для покупателей + AI Anti-Fraud панель контроля заказов для бизнеса.",
      gwBuyerKicker: "ДЛЯ ПОКУПАТЕЛЕЙ",
      gwBuyerTitle: "Я Покупатель",
      gwBuyerDesc: "Проверяйте магазины в Instagram, Telegram, WB и Ozon до оплаты. Индекс доверия 0–100, анализ скидок и жалобы покупателей.",
      gwBuyerBtn: "Войти как Покупатель →",
      gwSellerKicker: "ДЛЯ БИЗНЕСА (AI ANTI-FRAUD)",
      gwSellerTitle: "Я Продавец / Бизнес",
      gwSellerDesc: "Мониторинг заказов в реальном времени, ручная проверка подозрительных платежей, настройка правил защиты, интеграции и IP Guard.",
      gwSellerBtn: "Войти как Продавец →",
      switchRoleBtn: "Сменить роль",

      bhPill: "Для покупателей",
      bhTitleLine1: "Проверь магазин",
      bhTitlePre: "перед ",
      bhTitleAccent: "покупкой",
      bhSubtitle: "Вставьте ссылку на сайт, Instagram/Telegram-профиль или карточку маркетплейса. За секунду оценим индекс доверия, цену и жалобы.",
      bhCheckBtn: "Проверить →",
      bhToggleDetails: "Параметры сделки ▾",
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

      brTitle: "Результат проверки продавца",
      brNewCheck: "← На главную",
      brTrustLabel: "Индекс доверия",
      brDiscountKpi: "Отклонение цены",
      brComplaintsKpi: "Жалобы базы",
      brTabOverview: "Обзор",
      brTabDetails: "Детали анализа",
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
      smWhyTitle: "Почему заказ отмечен",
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
    },
    en: {
      pageTitle: "VeriFlow — AntiFraud & AI Anti-Fraud",
      gwBrandSub: "Dual-Role Security Platform",
      gwPill: "Two-Sided Transaction Protection",
      gwTitle: "Choose Your VeriFlow Mode",
      gwSubtitle: "Buyer storefront verification + AI Anti-Fraud merchant order triage in one Rust-native platform.",
      gwBuyerKicker: "FOR BUYERS",
      gwBuyerTitle: "I am a Buyer",
      gwBuyerDesc: "Verify Instagram, Telegram, WB, and Ozon sellers before paying. 0–100 Trust Score, price anomaly check, and community reports.",
      gwBuyerBtn: "Enter as Buyer →",
      gwSellerKicker: "FOR MERCHANTS (AI ANTI-FRAUD)",
      gwSellerTitle: "I am a Seller / Business",
      gwSellerDesc: "Real-time order monitoring, manual review queue, protection rules, webhooks, and IP Guard account security.",
      gwSellerBtn: "Enter as Seller →",
      switchRoleBtn: "Switch Role",

      bhPill: "For buyers",
      bhTitleLine1: "Check any store",
      bhTitlePre: "before ",
      bhTitleAccent: "buying",
      bhSubtitle: "Paste a store URL, Instagram/Telegram handle, or marketplace listing for an instant Trust Score and complaint check.",
      bhCheckBtn: "Check →",
      bhToggleDetails: "Deal Details ▾",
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

      brTitle: "Seller Verification Report",
      brNewCheck: "← Home",
      brTrustLabel: "Trust Score",
      brDiscountKpi: "Price Gap",
      brComplaintsKpi: "Reports",
      brTabOverview: "Overview",
      brTabDetails: "Analysis Details",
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
      smWhyTitle: "Why This Order Was Flagged",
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
      supportModalDesc: "Engineering team behind the Rust dual-role anti-fraud platform:",
    },
  };

  const BUYER_NAV_ITEMS = [
    { id: "buyer-home", ru: "Главная", en: "Home" },
    { id: "buyer-result", ru: "Проверка", en: "Check" },
    { id: "buyer-history", ru: "История проверок", en: "History" },
    { id: "buyer-tips", ru: "Советы", en: "Tips" },
  ];

  const SELLER_NAV_ITEMS = [
    { id: "seller-overview", ru: "Обзор", en: "Overview" },
    { id: "seller-transactions", ru: "Транзакции", en: "Transactions" },
    { id: "seller-manual", ru: "Проверка вручную", en: "Manual Review" },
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

  const BUYER_PRESETS = [
    {
      id: "bags",
      ru: "shop.bags.kg (82/100)",
      en: "shop.bags.kg (82/100)",
      platform: "instagram",
      data: { target: "shop.bags.kg", sellerPrice: "4500", marketPrice: "4800", currency: "KGS", age: "410", reviews: "148", rating: "4.9", email: "hello@bags.kg", prepay: false, noPickup: false, personalCard: false, stockPhotos: false },
    },
    {
      id: "iphone",
      ru: "iPhone -70% (Скам)",
      en: "iPhone -70% (Scam)",
      platform: "instagram",
      data: { target: "@tech_discount_kg", sellerPrice: "420", marketPrice: "1100", currency: "USD", age: "12", reviews: "2", rating: "3.1", email: "sales@tempmail.com", prepay: true, noPickup: true, personalCard: true, stockPhotos: true },
    },
    {
      id: "wb_clone",
      ru: "Клон WB (.xyz)",
      en: "WB Clone (.xyz)",
      platform: "wildberries",
      data: { target: "http://w1ldberries-pay.xyz", sellerPrice: "180", marketPrice: "490", currency: "USD", age: "4", reviews: "0", rating: "0", email: "pay@guerrillamail.com", prepay: true, noPickup: true, personalCard: true, stockPhotos: true },
    },
  ];

  const RISKY_TLDS = ["xyz", "top", "shop", "click", "icu", "cfd", "tk", "ml"];
  const DISPOSABLE_DOMAINS = ["tempmail.com", "10minutemail.com", "guerrillamail.com", "mailinator.com", "yopmail.com", "trashmail.com"];

  function normalizeSellerTarget(raw) {
    return (raw || "")
      .trim()
      .toLowerCase()
      .replace(/^https?:\/\//, "")
      .replace(/^www\./, "")
      .replace(/^@/, "")
      .split("?")[0]
      .split("#")[0]
      .replace(/\/+$/, "");
  }

  function hasSuspiciousPattern(raw) {
    const host = normalizeSellerTarget(raw).split("/")[0];
    const isRawIp = /^\d{1,3}(\.\d{1,3}){3}$/.test(host);
    const isPunycode = host.includes("xn--");
    const tld = host.includes(".") ? host.split(".").pop() : "";
    const isRiskyTld = RISKY_TLDS.includes(tld);
    const typosquat = host.includes("w1ldberries") || host.includes("oz0n") || host.includes("kaspi-pay") || host.includes("app1e");
    return isRawIp || isPunycode || isRiskyTld || typosquat;
  }

  function isDisposableEmail(email) {
    const idx = email.indexOf("@");
    return idx !== -1 && DISPOSABLE_DOMAINS.includes(email.slice(idx + 1).trim().toLowerCase());
  }

  function evaluateBuyerCheck(saveToHistory) {
    const start = performance.now();
    const targetInput = document.getElementById("bc-target").value.trim() || "shop.bags.kg";
    const normalized = normalizeSellerTarget(targetInput);
    const sellerPrice = Math.max(0.01, parseFloat(document.getElementById("bc-seller-price").value) || 1);
    const marketPrice = Math.max(0.01, parseFloat(document.getElementById("bc-market-price").value) || sellerPrice);
    const currency = document.getElementById("bc-currency").value || "KGS";
    const age = Math.max(0, parseInt(document.getElementById("bc-age").value, 10) || 0);
    const reviews = Math.max(0, parseInt(document.getElementById("bc-reviews").value, 10) || 0);
    const rating = Math.min(5, Math.max(0, parseFloat(document.getElementById("bc-rating").value) || 0));
    const email = (document.getElementById("bc-email").value || "").trim().toLowerCase();
    const prepay = Boolean(document.getElementById("bc-prepay").checked);
    const noPickup = Boolean(document.getElementById("bc-no-pickup").checked);
    const personalCard = Boolean(document.getElementById("bc-personal-card").checked);
    const stockPhotos = Boolean(document.getElementById("bc-stock-photos").checked);

    const discount = marketPrice > 0 ? Math.max(0, ((marketPrice - sellerPrice) / marketPrice) * 100) : 0;
    const complaints = Number(state.complaints[normalized] || 0);
    const suspicious = hasSuspiciousPattern(targetInput) || stockPhotos || isDisposableEmail(email);

    const reasons = [];
    let ruleScore = 0;
    if (discount >= 40) {
      const imp = discount >= 60 ? 34 : 22;
      ruleScore += imp;
      reasons.push({ source: "RULE", impact: imp, titleRu: `Аномальная скидка (-${discount.toFixed(0)}%)`, titleEn: `Price Anomaly (-${discount.toFixed(0)}%)`, descRu: "Цена существенно ниже рыночной.", descEn: "Seller quote is steeply below market." });
    }
    if (age <= 30) {
      const imp = age <= 7 ? 28 : 20;
      ruleScore += imp;
      reasons.push({ source: "RULE", impact: imp, titleRu: `Свежий профиль/домен (${age} дн.)`, titleEn: `Fresh Account (${age}d)`, descRu: "Недостаточная история работы продавца.", descEn: "Account tenure is under 30 days." });
    }
    if (prepay && noPickup) {
      ruleScore += 25;
      reasons.push({ source: "RULE", impact: 25, titleRu: "100% предоплата + отказ от осмотра", titleEn: "Full Prepayment + No Pickup", descRu: "Продавец отказывает в самовывозе.", descEn: "Requires upfront transfer without inspection." });
    } else if (prepay) {
      ruleScore += 10;
      reasons.push({ source: "RULE", impact: 10, titleRu: "Требует 100% предоплату", titleEn: "Full Prepayment", descRu: "Оплата до получения товара.", descEn: "Upfront payment required." });
    }
    if (personalCard) {
      ruleScore += 20;
      reasons.push({ source: "RULE", impact: 20, titleRu: "Перевод на личную карту (P2P)", titleEn: "Personal Card P2P Transfer", descRu: "Отсутствует защита чарджбэком.", descEn: "P2P transfers forfeit chargeback rights." });
    }
    if (complaints >= 1) {
      const imp = 20 + Math.min(25, complaints * 8);
      ruleScore += imp;
      reasons.push({ source: "RULE", impact: imp, titleRu: `Жалобы покупателей (${complaints})`, titleEn: `Community Reports (${complaints})`, descRu: "Зафиксированы жалобы в базе сообщества.", descEn: "Community complaints recorded." });
    }
    if (reviews < 5 || rating < 3.4) {
      ruleScore += 15;
      reasons.push({ source: "RULE", impact: 15, titleRu: "Мало отзывов или низкий рейтинг", titleEn: "Thin Reviews / Low Rating", descRu: `Отзывов: ${reviews}, рейтинг: ${rating.toFixed(1)}.`, descEn: `${reviews} reviews, rating ${rating.toFixed(1)}.` });
    }
    if (suspicious) {
      ruleScore += 18;
      reasons.push({ source: "RULE", impact: 18, titleRu: "Подозрительный домен, фото или email", titleEn: "Suspicious Target / Photos / Email", descRu: "Рисковый TLD, мимикрия или временная почта.", descEn: "Risky TLD, lookalike domain, or disposable inbox." });
    }
    ruleScore = Math.min(100, ruleScore);

    const logit =
      -1.45 +
      (discount >= 40 ? 1.3 : -0.35) +
      (age <= 30 ? 1.0 : -0.45) +
      (personalCard ? 0.75 : -0.2) +
      (complaints >= 1 ? 1.2 : -0.15);
    const mlScore = Math.min(100, Math.max(0, (1 / (1 + Math.exp(-logit))) * 100));

    let riskScore = Math.min(100, Math.max(0, mlScore * 0.5 + ruleScore * 0.5));
    if (complaints >= 2 || ruleScore >= 70) riskScore = Math.max(riskScore, 70);
    const trustScore = Math.round(Math.min(100, Math.max(0, 100 - riskScore)));
    const verdict = trustScore >= 70 ? "SAFE" : trustScore >= 40 ? "CAUTION" : "SCAM";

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
      reasons: reasons.sort((a, b) => b.impact - a.impact),
      latencyMs: Math.max(0.05, performance.now() - start),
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

  /* ================= RENDER BUYER VIEWS ================= */
  function renderBuyerPlatforms() {
    const row = document.getElementById("bh-platforms-row");
    clearNode(row);
    for (const p of BUYER_PLATFORMS) {
      const btn = el("button", "platform-pill" + (state.platform === p.id ? " is-active" : ""));
      btn.type = "button";
      if (p.id === "instagram") {
        btn.appendChild(createInstagramIcon());
      } else if (p.badge) {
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
      { num: "01", ruT: "Вставьте ссылку", enT: "Paste Link", ruD: "Сайт, Instagram, Telegram или WB/Ozon", enD: "Site, Instagram, Telegram, or marketplace" },
      { num: "02", ruT: "AI-анализ", enT: "AI Scoring", ruD: "ML-модель + 7 правил + база жалоб", enD: "ML ensemble + 7 rules + reports" },
      { num: "03", ruT: "Вердикт 0–100", enT: "0–100 Verdict", ruD: "Индекс доверия и защита перевода", enD: "Trust Score and safe-pay steps" },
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
      { ruT: "18 000+ проверок", enT: "18,000+ Checks", ruD: "Живой скоринг магазинов и соцсетей.", enD: "Live scoring of stores and social shops." },
      { ruT: "92% точность", enT: "92% Accuracy", ruD: "Выявление фейковых скидок и клонов.", enD: "Detects fake discounts and lookalikes." },
      { ruT: "Защита от P2P", enT: "P2P Guard", ruD: "Предупреждаем о рисковых переводах на карту.", enD: "Flags risky personal card transfers." },
      { ruT: "Без данных карты", enT: "Zero Card Input", ruD: "Проверяем только публичные сигналы.", enD: "Analyzes only public seller signals." },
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

    const presetsEl = document.getElementById("buyer-presets");
    clearNode(presetsEl);
    for (const p of BUYER_PRESETS) {
      const btn = el("button", "preset-btn", lang === "ru" ? p.ru : p.en);
      btn.type = "button";
      btn.addEventListener("click", () => {
        state.platform = p.platform;
        renderBuyerPlatforms();
        const d = p.data;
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
        evaluateBuyerCheck(true);
        switchBuyerTab("buyer-result");
      });
      presetsEl.appendChild(btn);
    }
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
    badge.textContent = rep.verdict;
    badge.className = "badge " + (rep.verdict === "SCAM" ? "badge-block" : rep.verdict === "CAUTION" ? "badge-review" : "badge-approve");

    const bar = document.getElementById("br-trust-bar");
    bar.style.width = `${rep.trustScore}%`;
    bar.className = "progress-fill " + (rep.verdict === "SCAM" ? "fill-block" : rep.verdict === "CAUTION" ? "fill-review" : "fill-approve");

    const ov = document.getElementById("br-overview-summary");
    clearNode(ov);
    ov.appendChild(
      el(
        "p",
        "card-subtitle",
        lang === "ru"
          ? `Цена: ${rep.sellerPrice} ${rep.currency} (рынок ${rep.marketPrice} ${rep.currency}), возраст: ${rep.age} дн., отзывов: ${rep.reviews}, рейтинг: ${rep.rating.toFixed(1)}.`
          : `Price: ${rep.sellerPrice} ${rep.currency} (market ${rep.marketPrice} ${rep.currency}), age: ${rep.age}d, reviews: ${rep.reviews}, rating: ${rep.rating.toFixed(1)}.`
      )
    );

    const det = document.getElementById("br-factors-list");
    clearNode(det);
    if (rep.reasons.length === 0) {
      det.appendChild(el("div", "empty-box", lang === "ru" ? "Признаков высокого риска не обнаружено." : "No elevated risk factors detected."));
    } else {
      for (const r of rep.reasons) {
        const card = el("div", "factor-item");
        const head = el("div", "factor-head");
        const left = el("div", "factor-left");
        left.appendChild(el("span", "source-tag", r.source));
        left.appendChild(el("span", "factor-title", lang === "ru" ? r.titleRu : r.titleEn));
        head.appendChild(left);
        head.appendChild(el("span", "factor-impact mono", `+${r.impact}`));
        card.appendChild(head);
        card.appendChild(el("p", "factor-desc", lang === "ru" ? r.descRu : r.descEn));
        det.appendChild(card);
      }
    }

    const recsEl = document.getElementById("br-recs-list");
    clearNode(recsEl);
    const recs =
      rep.verdict === "SCAM"
        ? lang === "ru"
          ? ["Не переводите деньги на личную карту (P2P).", "Требуйте оплату при получении после осмотра."]
          : ["Do not send P2P card transfers.", "Insist on inspect-before-pay or escrow."]
        : lang === "ru"
        ? ["Проверьте историю аккаунта и отзывы.", "Используйте карту с 3-D Secure."]
        : ["Verify account history and reviews.", "Pay via 3-D Secure checkout."];
    for (const r of recs) recsEl.appendChild(el("li", "", r));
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

  /* ================= RENDER SELLER VIEWS (5260510149720352870.jpg) ================= */
  function statusBadgeNode(status, lang) {
    const upper = status.toUpperCase();
    const cls = upper === "BLOCK" ? "badge-block" : upper === "REVIEW" ? "badge-review" : "badge-approve";
    const text =
      lang === "ru"
        ? upper === "BLOCK"
          ? "Заблокирован"
          : upper === "REVIEW"
          ? "На проверке"
          : "Одобрен"
        : upper === "BLOCK"
        ? "Blocked"
        : upper === "REVIEW"
        ? "Review"
        : "Approved";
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

    const tdAmt = el("td", "mono", `${order.amount.toLocaleString("ru-RU")} ${order.currency}`);
    tr.appendChild(tdAmt);

    const tdRisk = el("td", "mono", `${order.risk}%`);
    tdRisk.style.fontWeight = "700";
    tdRisk.style.color = order.risk >= 70 ? "#B92D2D" : order.risk >= 40 ? "#B56A10" : "#216E39";
    tr.appendChild(tdRisk);

    const tdSig = document.createElement("td");
    const sigWrap = el("div", "presets-row");
    const sigs = lang === "ru" ? order.signalsRu : order.signalsEn;
    sigs.slice(0, 2).forEach((s) => sigWrap.appendChild(el("span", "mini-tag", s)));
    tdSig.appendChild(sigWrap);
    tr.appendChild(tdSig);

    const tdDec = document.createElement("td");
    tdDec.appendChild(statusBadgeNode(order.status, lang));
    tr.appendChild(tdDec);

    return tr;
  }

  function renderSellerOverview() {
    const lang = state.lang;
    const total = state.orders.length;
    const review = state.orders.filter((o) => o.status === "REVIEW").length;
    const blocked = state.orders.filter((o) => o.status === "BLOCK").length;
    const approved = state.orders.filter((o) => o.status === "APPROVE").length;

    const kpis = [
      { ru: "Проверено заказов", en: "Orders Checked", val: total, cls: "" },
      { ru: "На проверке", en: "In Review", val: review, cls: "color:#B56A10" },
      { ru: "Заблокировано", en: "Blocked", val: blocked, cls: "color:#B92D2D" },
      { ru: "Нужна проверка", en: "Needs Review", val: review, cls: "color:#6B242B" },
    ];
    const kpiGrid = document.getElementById("so-kpi-grid");
    clearNode(kpiGrid);
    for (const k of kpis) {
      const card = el("div", "card stack-sm");
      card.appendChild(el("div", "uppercase-label", lang === "ru" ? k.ru : k.en));
      const v = el("div", "trust-big-num mono", String(k.val));
      v.style.fontSize = "28px";
      if (k.cls) v.setAttribute("style", "font-size:28px;" + k.cls);
      card.appendChild(v);
      kpiGrid.appendChild(card);
    }

    // Stacked bar legend + SVG chart
    const leg = document.getElementById("so-bar-legend");
    clearNode(leg);
    [
      { color: "#216E39", ru: "Одобрено", en: "Approved" },
      { color: "#B56A10", ru: "Проверка", en: "Review" },
      { color: "#B92D2D", ru: "Блок", en: "Blocked" },
    ].forEach((item) => {
      const span = el("span", "legend-item");
      const dot = el("span", "legend-dot");
      dot.style.backgroundColor = item.color;
      span.appendChild(dot);
      span.appendChild(el("span", "", lang === "ru" ? item.ru : item.en));
      leg.appendChild(span);
    });

    const barWrap = document.getElementById("so-bar-chart");
    clearNode(barWrap);
    const days = [
      { label: "10 дек", a: 14, r: 2, b: 1 },
      { label: "11 дек", a: 18, r: 3, b: 2 },
      { label: "12 дек", a: 16, r: 2, b: 1 },
      { label: "13 дек", a: 21, r: 4, b: 2 },
      { label: "14 дек", a: Math.max(4, approved * 4), r: Math.max(1, review * 2), b: Math.max(1, blocked * 2) },
    ];
    const svg = svgEl("svg", { width: "440", height: "160", viewBox: "0 0 440 160" });
    days.forEach((d, idx) => {
      const x = 28 + idx * 82;
      const scale = 4.2;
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

    // Donut SVG
    const donutWrap = document.getElementById("so-donut-chart");
    clearNode(donutWrap);
    const dSvg = svgEl("svg", { width: "130", height: "130", viewBox: "0 0 130 130" });
    const r = 46;
    const c = 2 * Math.PI * r;
    const sum = Math.max(1, total);
    const segs = [
      { count: approved, color: "#216E39" },
      { count: review, color: "#B56A10" },
      { count: blocked, color: "#B92D2D" },
    ];
    let offset = 0;
    segs.forEach((s) => {
      const len = (s.count / sum) * c;
      if (len > 0) {
        dSvg.appendChild(
          svgEl("circle", {
            cx: 65,
            cy: 65,
            r,
            fill: "none",
            stroke: s.color,
            "stroke-width": 16,
            "stroke-dasharray": `${len} ${c - len}`,
            "stroke-dashoffset": -offset,
            transform: "rotate(-90 65 65)",
          })
        );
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

    // Recent suspicious orders
    const tbody = document.getElementById("so-suspicious-tbody");
    clearNode(tbody);
    state.orders
      .filter((o) => o.status !== "APPROVE")
      .slice(0, 4)
      .forEach((o) => tbody.appendChild(renderOrderRow(o, lang)));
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
    [
      { id: "ALL", ru: "Все", en: "All" },
      { id: "APPROVE", ru: "Одобренные", en: "Approved" },
      { id: "REVIEW", ru: "На проверке", en: "In Review" },
      { id: "BLOCK", ru: "Заблокированные", en: "Blocked" },
    ].forEach((t) => {
      const btn = el(
        "button",
        "subtab-btn" + (state.txFilter === t.id ? " is-active" : ""),
        `${lang === "ru" ? t.ru : t.en} (${counts[t.id]})`
      );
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
    if (slice.length === 0) {
      const tr = document.createElement("tr");
      const td = el("td", "card-subtitle", lang === "ru" ? "Заказы по фильтрам не найдены." : "No matching orders.");
      td.colSpan = 6;
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      slice.forEach((o) => tbody.appendChild(renderOrderRow(o, lang)));
    }
    document.getElementById("st-page-info").textContent = `${state.txPage} / ${maxPage}`;
  }

  function renderSellerManual() {
    const lang = state.lang;
    const order = state.orders.find((o) => o.id === state.selectedOrderId) || state.orders[0];
    if (!order) return;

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
    indBox.appendChild(
      el(
        "div",
        "mini-tag mono",
        (lang === "ru" ? "Неудачных попыток: " : "Failed attempts: ") + order.failedAttempts
      )
    );

    const whyBox = document.getElementById("sm-why-reasons");
    clearNode(whyBox);
    if (order.reasons.length === 0) {
      whyBox.appendChild(el("div", "empty-box", lang === "ru" ? "Факторов риска нет." : "No risk factors."));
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
  }

  function applyManualDecision(newStatus) {
    const order = state.orders.find((o) => o.id === state.selectedOrderId);
    if (!order) return;
    order.status = newStatus;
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
    const tbody = document.getElementById("sa-log-tbody");
    clearNode(tbody);
    for (const row of state.auditLogs) {
      const tr = document.createElement("tr");
      tr.appendChild(el("td", "mono", row.time));
      tr.appendChild(el("td", "mono", row.module));
      tr.appendChild(el("td", "mono", row.action));
      tr.appendChild(el("td", "", row.details));
      tbody.appendChild(tr);
    }
  }

  /* ================= SIMULATOR MODAL (ML + 7 RULES) ================= */
  const TX_CATEGORIES = [
    { value: "electronics", ru: "Электроника", en: "Electronics" },
    { value: "retail", ru: "Ритейл", en: "Retail" },
    { value: "digital_goods", ru: "Цифровые товары", en: "Digital Goods" },
    { value: "crypto_exchange", ru: "Криптобиржа", en: "Crypto" },
  ];
  const RATES = { KGS: 0.0115, USD: 1.0, EUR: 1.08, KZT: 0.0021, RUB: 0.011 };

  function submitSimOrder() {
    const amount = Math.max(1, parseFloat(document.getElementById("tx-amount").value) || 1000);
    const currency = document.getElementById("tx-currency").value || "KGS";
    const category = document.getElementById("tx-category").value || "electronics";
    const email = document.getElementById("tx-email").value.trim() || "buyer@mail.com";
    const city = document.getElementById("tx-city").value.trim() || "г. Бишкек";
    const items = Math.max(1, parseInt(document.getElementById("tx-items").value, 10) || 1);
    const cardCountry = document.getElementById("tx-card-country").value.trim().toUpperCase() || "KG";
    const ipCountry = document.getElementById("tx-ip-country").value.trim().toUpperCase() || "KG";
    const velocity = Math.max(0, parseInt(document.getElementById("tx-velocity").value, 10) || 0);
    const age = Math.max(0, parseInt(document.getElementById("tx-age").value, 10) || 0);
    const hour = Math.min(23, Math.max(0, parseInt(document.getElementById("tx-hour").value, 10) || 12));
    const isNewDevice = Boolean(document.getElementById("tx-new-device").checked);

    const amountUsd = amount * (RATES[currency] || 1);
    const geoMismatch = cardCountry !== ipCountry;
    const reasons = [];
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

    const id = "#" + (10483 + state.orders.length);
    const newOrder = {
      id,
      date: "14 дек",
      dateEn: "14 Dec",
      isToday: true,
      customer: email,
      city,
      items,
      amount,
      currency: currency === "KGS" ? "сом" : currency,
      paymentMethod: "Банковская карта",
      paymentMethodEn: "Bank Card",
      cardCountry,
      ip: "185.220.101.14",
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
    };

    state.orders.unshift(newOrder);
    state.selectedOrderId = id;
    logAudit("seller_simulator", "analyze_order", `${id} -> ${status} (${risk}%)`);
    document.getElementById("sim-modal").classList.add("is-hidden");
    renderSellerOverview();
    renderSellerTransactions();
    renderSellerManual();
    switchSellerTab("seller-manual");
  }

  /* ================= IP GUARD, TEAM, ARCH ================= */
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
      document.getElementById("ipg-challenge-desc").textContent = lang === "ru" ? `Введите 6-значный код для ${ip}.` : `Enter 6-digit code for ${ip}.`;
      document.getElementById("ipg-demo-code").textContent = (lang === "ru" ? "Демо-код: " : "Demo code: ") + code;
      document.getElementById("ipg-code-input").value = "";
      challengeBox.classList.remove("is-hidden");
    }
  }

  function verifyIpChallenge() {
    if (!state.activeChallenge) return;
    const entered = document.getElementById("ipg-code-input").value.trim();
    if (entered !== state.activeChallenge.code) return;
    if (!state.trustedIps.includes(state.activeChallenge.ip)) state.trustedIps.push(state.activeChallenge.ip);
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
      ["TLS", "Reqwest 0.12 · Rustls-TLS (zero C deps)"],
      ["ML + Engines", "Buyer + Seller Engines · 24 Stumps + Logistic"],
      ["Frontend", "Leptos 0.6 CSR · WASM · PWA manifest.json"],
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

  /* ================= NAVIGATION & SHELL SWITCHING ================= */
  function renderNavs() {
    const lang = state.lang;
    const bDesk = document.getElementById("buyer-desktop-nav");
    const bMob = document.getElementById("buyer-mobile-nav");
    clearNode(bDesk);
    clearNode(bMob);
    for (const item of BUYER_NAV_ITEMS) {
      const lbl = lang === "ru" ? item.ru : item.en;
      const dBtn = el("button", "buyer-nav-link" + (state.buyerTab === item.id ? " is-active" : ""), lbl);
      dBtn.type = "button";
      dBtn.addEventListener("click", () => switchBuyerTab(item.id));
      bDesk.appendChild(dBtn);

      const mBtn = el("button", "mobile-nav-btn" + (state.buyerTab === item.id ? " is-active" : ""), lbl);
      mBtn.type = "button";
      mBtn.addEventListener("click", () => switchBuyerTab(item.id));
      bMob.appendChild(mBtn);
    }

    const sSide = document.getElementById("seller-sidebar-nav");
    const sMob = document.getElementById("seller-mobile-nav");
    clearNode(sSide);
    clearNode(sMob);
    SELLER_NAV_ITEMS.forEach((item, idx) => {
      const lbl = lang === "ru" ? item.ru : item.en;
      const sBtn = el("button", "sidebar-link" + (state.sellerTab === item.id ? " is-active" : ""), lbl);
      sBtn.type = "button";
      sBtn.addEventListener("click", () => switchSellerTab(item.id));
      sSide.appendChild(sBtn);

      if (idx < 5) {
        const mBtn = el("button", "mobile-nav-btn" + (state.sellerTab === item.id ? " is-active" : ""), lbl);
        mBtn.type = "button";
        mBtn.addEventListener("click", () => switchSellerTab(item.id));
        sMob.appendChild(mBtn);
      }
    });
  }

  function switchBuyerTab(tabId) {
    state.buyerTab = tabId;
    document.querySelectorAll("#buyer-shell .tab-panel").forEach((p) => {
      p.classList.toggle("is-active", p.id === "panel-" + tabId);
    });
    renderNavs();
  }

  function switchSellerTab(tabId) {
    state.sellerTab = tabId;
    document.querySelectorAll("#seller-shell .tab-panel").forEach((p) => {
      p.classList.toggle("is-active", p.id === "panel-" + tabId);
    });
    renderNavs();
  }

  function enterRole(role) {
    state.role = role;
    saveVisitRole(role);
    document.getElementById("role-gateway").classList.add("is-hidden");
    document.getElementById("buyer-shell").classList.toggle("is-hidden", role !== "buyer");
    document.getElementById("seller-shell").classList.toggle("is-hidden", role !== "seller");
    if (role === "buyer") switchBuyerTab(state.buyerTab || "buyer-home");
    else switchSellerTab(state.sellerTab || "seller-overview");
  }

  function openRoleGateway() {
    state.role = null;
    saveVisitRole(null);
    document.getElementById("buyer-shell").classList.add("is-hidden");
    document.getElementById("seller-shell").classList.add("is-hidden");
    document.getElementById("role-gateway").classList.remove("is-hidden");
  }

  function applyTranslations() {
    const dict = UI_TEXT[state.lang];
    document.documentElement.lang = state.lang;
    document.title = dict.pageTitle;
    document.querySelectorAll("[data-i18n]").forEach((node) => {
      const k = node.getAttribute("data-i18n");
      if (dict[k]) node.textContent = dict[k];
    });
    document.querySelectorAll(".lang-btn").forEach((btn) => {
      btn.classList.toggle("is-active", btn.getAttribute("data-lang") === state.lang);
    });

    const bPts = document.getElementById("gw-buyer-points");
    const sPts = document.getElementById("gw-seller-points");
    clearNode(bPts);
    clearNode(sPts);
    const pts =
      state.lang === "ru"
        ? { b: ["Индекс доверия 0–100 (SAFE / CAUTION / SCAM)", "Анализ скидок, возраста и P2P-рисков", "База жалоб и 6-категорийный гайд"], s: ["Обзор безопасности: KPI + графики + заказы в сом", "Проверка вручную: Разрешить / Отклонить", "7 правил защиты, Интеграции и IP Guard"] }
        : { b: ["0–100 Trust Score (SAFE / CAUTION / SCAM)", "Discount, age & P2P risk check", "Community reports & 6-category guide"], s: ["Security Overview: KPIs, charts & KGS orders", "Manual Review: Approve / Decline / Hold", "7 rules, Integrations & IP Guard"] };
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

    const txPre = document.getElementById("tx-presets");
    clearNode(txPre);
    [
      { ru: "Подозрительный КГ-заказ", en: "Suspicious KG Order", amt: "12900", cur: "KGS", cat: "electronics", em: "akyl@mail.com", cc: "KG", ic: "KZ", vel: "3", age: "5", hr: "3", nd: true },
      { ru: "Обычная покупка", en: "Normal Order", amt: "3200", cur: "KGS", cat: "retail", em: "meerim@gmail.com", cc: "KG", ic: "KG", vel: "0", age: "280", hr: "14", nd: false },
    ].forEach((p) => {
      const b = el("button", "preset-btn", state.lang === "ru" ? p.ru : p.en);
      b.type = "button";
      b.addEventListener("click", () => {
        document.getElementById("tx-amount").value = p.amt;
        document.getElementById("tx-currency").value = p.cur;
        document.getElementById("tx-category").value = p.cat;
        document.getElementById("tx-email").value = p.em;
        document.getElementById("tx-card-country").value = p.cc;
        document.getElementById("tx-ip-country").value = p.ic;
        document.getElementById("tx-velocity").value = p.vel;
        document.getElementById("tx-age").value = p.age;
        document.getElementById("tx-hour").value = p.hr;
        document.getElementById("tx-new-device").checked = p.nd;
      });
      txPre.appendChild(b);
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
  }

  function init() {
    mountStaticIcons();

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

    document.getElementById("bc-toggle-details").addEventListener("click", () => {
      state.detailsOpen = !state.detailsOpen;
      document.getElementById("bc-deal-details").classList.toggle("is-hidden", !state.detailsOpen);
    });

    document.getElementById("buyer-check-form").addEventListener("submit", (e) => {
      e.preventDefault();
      evaluateBuyerCheck(true);
      switchBuyerTab("buyer-result");
    });

    document.getElementById("btn-open-sample-report").addEventListener("click", () => {
      evaluateBuyerCheck(true);
      switchBuyerTab("buyer-result");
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

    document.getElementById("btn-report-scam").addEventListener("click", () => {
      if (!state.currentReport) return;
      const n = state.currentReport.normalized;
      state.complaints[n] = Number(state.complaints[n] || 0) + 1;
      saveJson(COMPLAINTS_KEY, state.complaints);
      evaluateBuyerCheck(true);
    });
    document.getElementById("btn-confirm-trust").addEventListener("click", () => {
      if (!state.currentReport) return;
      const n = state.currentReport.normalized;
      state.complaints[n] = Math.max(0, Number(state.complaints[n] || 0) - 1);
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
      renderGuideAndBlog();
    });

    // Seller handlers
    document.getElementById("btn-see-all-tx").addEventListener("click", () => switchSellerTab("seller-transactions"));
    document.getElementById("btn-back-to-tx").addEventListener("click", () => switchSellerTab("seller-transactions"));

    document.getElementById("st-search").addEventListener("input", (e) => {
      state.txSearch = e.target.value;
      state.txPage = 1;
      renderSellerTransactions();
    });
    document.getElementById("st-period").addEventListener("change", (e) => {
      state.txPeriod = e.target.value;
      state.txPage = 1;
      renderSellerTransactions();
    });
    document.getElementById("st-amount-filter").addEventListener("change", (e) => {
      state.txAmountFilter = e.target.value;
      state.txPage = 1;
      renderSellerTransactions();
    });
    document.getElementById("st-risk-filter").addEventListener("change", (e) => {
      state.txRiskFilter = e.target.value;
      state.txPage = 1;
      renderSellerTransactions();
    });
    document.getElementById("st-reset-btn").addEventListener("click", () => {
      state.txFilter = "ALL";
      state.txSearch = "";
      state.txPeriod = "all";
      state.txAmountFilter = "all";
      state.txRiskFilter = "all";
      document.getElementById("st-search").value = "";
      document.getElementById("st-period").value = "all";
      document.getElementById("st-amount-filter").value = "all";
      document.getElementById("st-risk-filter").value = "all";
      renderSellerTransactions();
    });
    document.getElementById("st-prev-btn").addEventListener("click", () => {
      if (state.txPage > 1) {
        state.txPage -= 1;
        renderSellerTransactions();
      }
    });
    document.getElementById("st-next-btn").addEventListener("click", () => {
      state.txPage += 1;
      renderSellerTransactions();
    });

    document.getElementById("sm-btn-approve").addEventListener("click", () => applyManualDecision("APPROVE"));
    document.getElementById("sm-btn-block").addEventListener("click", () => applyManualDecision("BLOCK"));
    document.getElementById("sm-btn-review").addEventListener("click", () => applyManualDecision("REVIEW"));

    document.getElementById("sr-check-all").addEventListener("change", (e) => { state.sellerSettings.checkAll = e.target.checked; });
    document.getElementById("sr-auto-block").addEventListener("change", (e) => { state.sellerSettings.autoBlock = e.target.checked; });
    document.getElementById("sr-medium-review").addEventListener("change", (e) => { state.sellerSettings.mediumReview = e.target.checked; });
    document.getElementById("sr-block-threshold").addEventListener("change", (e) => { state.sellerSettings.blockThreshold = Number(e.target.value) || 80; });

    document.getElementById("si-toggle-provider").addEventListener("click", () => {
      state.sellerSettings.providerConnected = !state.sellerSettings.providerConnected;
      const b = document.getElementById("si-provider-badge");
      if (state.sellerSettings.providerConnected) {
        b.className = "badge badge-approve";
        b.textContent = state.lang === "ru" ? "Подключено" : "Connected";
      } else {
        b.className = "badge badge-review";
        b.textContent = state.lang === "ru" ? "Ожидает подключения" : "Pending";
      }
    });

    document.getElementById("backend-toggle").addEventListener("change", async (e) => {
      const pill = document.getElementById("backend-status");
      if (!e.target.checked) {
        pill.textContent = "Offline";
        pill.className = "status-pill mono";
        return;
      }
      try {
        const ctrl = new AbortController();
        setTimeout(() => ctrl.abort(), 2000);
        const r = await fetch("http://127.0.0.1:8000/api/v1/network/ip", { signal: ctrl.signal });
        const d = await r.json();
        pill.textContent = `Connected (${d.ip})`;
        pill.className = "status-pill mono is-online";
      } catch (_) {
        pill.textContent = "Local API offline";
        pill.className = "status-pill mono is-error";
      }
    });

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

    document.querySelectorAll(".js-open-sim-modal").forEach((b) => {
      b.addEventListener("click", () => document.getElementById("sim-modal").classList.remove("is-hidden"));
    });
    document.getElementById("sim-modal-close").addEventListener("click", () => document.getElementById("sim-modal").classList.add("is-hidden"));
    document.getElementById("tx-scorer-form").addEventListener("submit", (e) => {
      e.preventDefault();
      submitSimOrder();
    });

    document.getElementById("btn-open-support-modal").addEventListener("click", () => document.getElementById("support-modal").classList.remove("is-hidden"));
    document.getElementById("support-modal-close").addEventListener("click", () => document.getElementById("support-modal").classList.add("is-hidden"));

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

    if (state.role) enterRole(state.role);
    else openRoleGateway();
  }

  document.addEventListener("DOMContentLoaded", init);
})();
