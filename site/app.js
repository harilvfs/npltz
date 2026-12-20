(() => {
  'use strict';

  const THEMES = [
    ['catppuccin-mocha', ['#1e1e2e', '#89b4fa', '#add8be']],
    ['dracula', ['#282a36', '#bd93f9', '#8be9fd']],
    ['everforest', ['#2d353b', '#a7c080', '#7fbbb3']],
    ['gruvbox', ['#282828', '#b8bb26', '#83a598']],
    ['light', ['#f6f6f4', '#3f5b9e', '#5e6e7e']],
    ['nord', ['#2e3440', '#88c0d0', '#a3be8c']],
    ['plain-dark', ['#000000', '#aaaaaa', '#888888']],
    ['rose-pine', ['#191724', '#c4a7e7', '#9ccfd8']],
    ['warm-reading', ['#f3e9d6', '#9c5a32', '#83705a']],
  ];

  const TEXT = {
    en: {
      metaDescription: 'npltz is a free, open-source, keyboard-driven Nepali calendar (Bikram Sambat) for the terminal. Convert dates, export months and browse BS dates with their AD matches, fully offline.',
      skip: 'Skip to content',
      ariaNav: 'Main navigation',
      navFeatures: 'Features',
      navInstall: 'Install',
      navUsage: 'Usage',
      navThemes: 'Themes',
      navChangelog: 'Changelog',
      language: 'Language',
      chooseTheme: 'Choose theme',
      ariaGithub: 'npltz on GitHub',
      github: 'GitHub',
      menu: 'Menu',
      heroEyebrow: 'NEPALI PATRO / TERMINAL UI',
      heroTitle: 'Bikram Sambat,',
      heroAccent: 'in your terminal.',
      heroCopy: 'npltz is a free, open-source, keyboard-driven Nepali calendar for the terminal. Browse BS dates with their AD matches, convert both ways and export months to your calendar app, fully offline.',
      ctaInstall: 'Install npltz',
      ctaSource: 'View source',
      metaOffline: 'Offline',
      metaLicense: 'MIT license',
      terminalPreview: 'npltz month view in a terminal',
      featuresEyebrow: 'WHAT IT DOES',
      featuresTitle: 'A small calendar that stays out of the way.',
      featuresCopy: 'Everything you need to read, convert and export Nepali dates, without leaving the terminal.',
      featureMonthTitle: 'Month view',
      featureMonthCopy: 'BS dates with their AD matches, navigated entirely by keyboard.',
      featureSpecialTitle: 'Special days',
      featureSpecialCopy: 'Both New Years and other special days are highlighted, with a celebration card.',
      featureConvertTitle: 'Date conversion',
      featureConvertCopy: 'Convert AD to BS and BS to AD, with one-line output for scripts and prompts.',
      featureExportTitle: 'Calendar export',
      featureExportCopy: 'Export a BS month as .ics and import it into any calendar app.',
      featureThemesTitle: 'Nine themes',
      featureThemesCopy: 'Catppuccin, Dracula, Gruvbox, Nord and more, with NO_COLOR support.',
      featureTermuxTitle: 'Termux ready',
      featureTermuxCopy: 'A phone-friendly layout, a day cursor and helpers built for Termux.',
      featureSetupTitle: 'Shell setup',
      featureSetupCopy: 'Shell completions and a man page install with one command.',
      featureOfflineTitle: 'Fully offline',
      featureOfflineCopy: 'Calendar data ships inside the binary. No network, no accounts.',
      installEyebrow: 'GET STARTED',
      installTitle: 'Install in one line.',
      installCopy: 'The install script detects Linux or Termux and your architecture, then installs the right binary.',
      recommended: '[RECOMMENDED]',
      installScriptTitle: 'Install script',
      installScriptCopy: 'One command for most Linux distributions and Termux.',
      copy: 'Copy command',
      installNote: 'Release binaries are published for Linux and Termux only. Elsewhere, build from source or use cargo install npltz.',
      alsoAndroid: 'Also available for Android',
      installBinstallCopy: 'Downloads a pre-built binary instead of compiling.',
      installCargoCopy: 'Compiles from source. Slower, but works anywhere Rust runs.',
      installSourceTitle: 'Build from source',
      usageEyebrow: 'COMMAND LINE',
      usageTitle: 'Everything from the terminal.',
      usageCopy: 'Inside the TUI, press ? for every shortcut. The commands below cover the rest.',
      cmdConvertTitle: 'Convert dates',
      cmdConvertCopy: 'Both directions, with the same data as the month view.',
      cmdShowTitle: 'Print today or a date',
      cmdShowCopy: 'Plain text, JSON or one compact line for prompts and widgets.',
      cmdMonthTitle: 'Month and week',
      cmdMonthCopy: 'An ASCII month view or the current BS week.',
      cmdExportTitle: 'Export',
      cmdExportCopy: 'Write .ics files for your calendar app.',
      cmdThemeTitle: 'Themes',
      cmdThemeCopy: 'Pick a palette, or reset to the default.',
      cmdThemeNote: 'NO_COLOR is honored, and npltz --no-color forces a plain rendering.',
      cmdSetupTitle: 'Setup and upkeep',
      cmdSetupCopy: 'Completions, man page, updates and removal.',
      themesEyebrow: 'MAKE IT YOURS',
      themesTitle: 'Nine palettes, one calendar.',
      themesCopy: 'Every theme from the TUI is available here too. Pick one to preview the site.',
      themesNote: 'Themes are shared with the TUI. NO_COLOR is honored when colors get in the way.',
      termuxEyebrow: 'ON YOUR PHONE',
      termuxTitle: 'Small enough for a phone.',
      termuxCopy: 'npltz degrades to a borderless layout in portrait, collapses the side panel into one line and follows resizes and rotation live. Since Termux has no mouse, Tab enables a day cursor that the arrow keys then move around the grid.',
      termuxGlanceTitle: 'A quick glance',
      termuxGlanceCopy: 'Show today without opening the TUI.',
      termuxHelpersTitle: 'Termux helpers',
      termuxHelpersCopy: 'Session-menu shortcut, boot and daily notifications, and an extra-keys layout with Tab, Esc and arrows.',
      termuxReadMore: 'Read the Termux guide',
      aboutEyebrow: 'UNDER THE HOOD',
      aboutTitle: 'Data built into the binary.',
      aboutCopy: 'calendar_data.json holds the day count of every month for BS 1975-2100 and drives AD to BS conversion as well as the month view. It is compiled in with include_str!, so no external files are needed at runtime.',
      aboutCopy2: 'The 1975-2090 table comes from the bikram-sambat project by medic. Years 2091-2100 extend that table from the public nepali-datetime dataset and are projected data, so treat those dates as provisional.',
      aboutCredit: 'Calendar data:',
      dataRange: 'BS 1975-2100',
      browseSource: 'Browse the source',
      footerTagline: 'Nepali dates, quietly.',
      footerNav: 'Footer navigation',
      source: 'Source',
      changelog: 'Changelog',
      androidApp: 'Android app',
      discord: 'Discord',
      license: 'MIT License',
      footerCredit: 'Open source. Made in Nepal.',
      footerBuilt: 'Built with Rust and Ratatui.',
      makeItYours: 'MAKE IT YOURS',
      close: 'Close',
      backToTop: 'Back to top',
      copied: 'Copied',
      theme_catppuccin_mocha: 'Catppuccin Mocha',
      theme_dracula: 'Dracula',
      theme_everforest: 'Everforest',
      theme_gruvbox: 'Gruvbox',
      theme_light: 'Light',
      theme_nord: 'Nord',
      theme_plain_dark: 'Plain dark',
      theme_rose_pine: 'Rosé Pine',
      theme_warm_reading: 'Warm reading',
    },
    ne: {
      metaDescription: 'npltz टर्मिनलका लागि निःशुल्क, खुला स्रोत र किबोर्डबाट चल्ने नेपाली (विक्रम संवत्) पात्रो हो। मिति बदल्नुहोस्, महिना निर्यात गर्नुहोस् र वि.सं. मितिसँगै इस्वी मिति हेर्नुहोस्, पूर्ण अफलाइन।',
      skip: 'सामग्रीमा जानुहोस्',
      ariaNav: 'मुख्य नेभिगेसन',
      navFeatures: 'विशेषताहरू',
      navInstall: 'स्थापना',
      navUsage: 'प्रयोग',
      navThemes: 'थिमहरू',
      navChangelog: 'परिवर्तन विवरण',
      language: 'भाषा',
      chooseTheme: 'थिम छान्नुहोस्',
      ariaGithub: 'GitHub मा npltz',
      github: 'GitHub',
      menu: 'मेनु',
      heroEyebrow: 'नेपाली पात्रो / टर्मिनल युआई',
      heroTitle: 'विक्रम संवत्,',
      heroAccent: 'तपाईंको टर्मिनलमा।',
      heroCopy: 'npltz टर्मिनलका लागि निःशुल्क, खुला स्रोत र किबोर्डबाट चल्ने नेपाली पात्रो हो। वि.सं. मितिसँगै इस्वी मिति हेर्नुहोस्, दुवैतर्फ मिति बदल्नुहोस् र महिना क्यालेन्डर एपमा निर्यात गर्नुहोस्। पूर्ण अफलाइन।',
      ctaInstall: 'npltz स्थापना गर्नुहोस्',
      ctaSource: 'स्रोत हेर्नुहोस्',
      metaOffline: 'अफलाइन',
      metaLicense: 'MIT इजाजतपत्र',
      terminalPreview: 'टर्मिनलमा npltz महिना दृश्य',
      featuresEyebrow: 'के गर्छ',
      featuresTitle: 'बाटो नछेक्ने सानो पात्रो।',
      featuresCopy: 'नेपाली मिति हेर्न, बदल्न र निर्यात गर्न चाहिने सबै कुरा, टर्मिनल छोड्नु नपरी।',
      featureMonthTitle: 'महिना दृश्य',
      featureMonthCopy: 'वि.सं. मितिसँग इस्वी मिति, पूरै किबोर्डबाट चलाउन मिल्ने।',
      featureSpecialTitle: 'विशेष दिन',
      featureSpecialCopy: 'दुवै नयाँ वर्ष र अन्य विशेष दिन उज्यालो देखिन्छन्, बधाई कार्डसहित।',
      featureConvertTitle: 'मिति रूपान्तरण',
      featureConvertCopy: 'इस्वीबाट वि.सं. र वि.सं.बाट इस्वी, स्क्रिप्ट र प्रम्प्टका लागि एक-लाइन आउटपुटसहित।',
      featureExportTitle: 'पात्रो निर्यात',
      featureExportCopy: 'वि.सं. महिनालाई .ics मा निर्यात गरी कुनै पनि क्यालेन्डर एपमा हाल्नुहोस्।',
      featureThemesTitle: 'नौ थिम',
      featureThemesCopy: 'Catppuccin, Dracula, Gruvbox, Nord लगायत, NO_COLOR समर्थनसहित।',
      featureTermuxTitle: 'Termux तयार',
      featureTermuxCopy: 'फोनअनुकूल लेआउट, दिन कर्सर र Termux का लागि सहयोगी सुविधाहरू।',
      featureSetupTitle: 'शेल सेटअप',
      featureSetupCopy: 'एउटै कमाण्डले शेल कम्प्लिसन र म्यान पेज स्थापना।',
      featureOfflineTitle: 'पूर्ण अफलाइन',
      featureOfflineCopy: 'पात्रो डेटा बाइनरीभित्रै हुन्छ। इन्टरनेट वा खाता चाहिँदैन।',
      installEyebrow: 'सुरु गर्नुहोस्',
      installTitle: 'एउटै लाइनमा स्थापना।',
      installCopy: 'स्थापना स्क्रिप्टले Linux वा Termux र तपाईंको आर्किटेक्चर पहिचान गरी सही बाइनरी स्थापना गर्छ।',
      recommended: '[सिफारिस गरिएको]',
      installScriptTitle: 'स्थापना स्क्रिप्ट',
      installScriptCopy: 'धेरैजसो Linux वितरण र Termux का लागि एउटै कमाण्ड।',
      copy: 'कमाण्ड प्रतिलिपि गर्नुहोस्',
      installNote: 'रिलिज बाइनरी Linux र Termux का लागि मात्र प्रकाशित हुन्छन्। अन्यत्र स्रोतबाट बनाउनुहोस् वा cargo install npltz प्रयोग गर्नुहोस्।',
      alsoAndroid: 'Android का लागि पनि उपलब्ध',
      installBinstallCopy: 'कम्पाइल नगरी तयार बाइनरी डाउनलोड गर्छ।',
      installCargoCopy: 'स्रोतबाट कम्पाइल गर्छ। ढिलो, तर Rust चल्ने जहाँ पनि काम गर्छ।',
      installSourceTitle: 'स्रोतबाट बनाउनुहोस्',
      usageEyebrow: 'कमाण्ड लाइन',
      usageTitle: 'सबै कुरा टर्मिनलबाटै।',
      usageCopy: 'TUI भित्र सबै सर्टकटका लागि ? थिच्नुहोस्। तलका कमाण्डले बाँकी कुरा समेट्छन्।',
      cmdConvertTitle: 'मिति बदल्नुहोस्',
      cmdConvertCopy: 'दुवै दिशामा, महिना दृश्यकै डेटाबाट।',
      cmdShowTitle: 'आज वा कुनै मिति देखाउनुहोस्',
      cmdShowCopy: 'सादा पाठ, JSON वा प्रम्प्ट र विजेटका लागि छोटो एक लाइन।',
      cmdMonthTitle: 'महिना र हप्ता',
      cmdMonthCopy: 'ASCII महिना दृश्य वा हालको वि.सं. हप्ता।',
      cmdExportTitle: 'निर्यात',
      cmdExportCopy: 'क्यालेन्डर एपका लागि .ics फाइल लेख्नुहोस्।',
      cmdThemeTitle: 'थिमहरू',
      cmdThemeCopy: 'रङ छान्नुहोस् वा पूर्वनिर्धारितमा फर्कनुहोस्।',
      cmdThemeNote: 'NO_COLOR समर्थित छ, र npltz --no-color ले सादा देखाउन बाध्य गर्छ।',
      cmdSetupTitle: 'सेटअप र मर्मत',
      cmdSetupCopy: 'कम्प्लिसन, म्यान पेज, अपडेट र हटाउने।',
      themesEyebrow: 'आफ्नो बनाउनुहोस्',
      themesTitle: 'नौ रङ, एउटै पात्रो।',
      themesCopy: 'TUI का सबै थिम यहाँ पनि उपलब्ध छन्। साइटमा हेर्न एउटा छान्नुहोस्।',
      themesNote: 'थिमहरू TUI सँगै साझा छन्। रङले बाधा पुर्याउँदा NO_COLOR समर्थित छ।',
      termuxEyebrow: 'तपाईंको फोनमा',
      termuxTitle: 'फोनका लागि पनि सानो।',
      termuxCopy: 'npltz ले पोर्ट्रेटमा बिना बोर्डर लेआउट देखाउँछ, साइड प्यानललाई एक लाइनमा खुम्च्याउँछ र साइज वा घुमाइलाई तुरुन्तै पछ्याउँछ। Termux मा माउस नहुने भएकाले Tab ले दिन कर्सर खोल्छ, त्यसपछि एरो कीले ग्रिडमा घुमाउन सकिन्छ।',
      termuxGlanceTitle: 'एक झलक',
      termuxGlanceCopy: 'TUI नखोली आजको मिति देखाउनुहोस्।',
      termuxHelpersTitle: 'Termux सहयोगी',
      termuxHelpersCopy: 'सेसन मेनु सर्टकट, बुट र दैनिक सूचना, र Tab, Esc र एरो सहितको अतिरिक्त-की लेआउट।',
      termuxReadMore: 'Termux गाइड पढ्नुहोस्',
      aboutEyebrow: 'भित्री कुरा',
      aboutTitle: 'डेटा बाइनरीभित्रै।',
      aboutCopy: 'calendar_data.json मा वि.सं. १९७५-२१०० सम्मको हरेक महिनाको दिन संख्या हुन्छ र यसैले इस्वी-वि.सं. रूपान्तरण र महिना दृश्य चलाउँछ। यो include_str! मार्फत भित्रै समावेश हुन्छ, त्यसैले रनटाइममा बाहिरी फाइल चाहिँदैन।',
      aboutCopy2: '१९७५-२०९० को तालिका medic को bikram-sambat परियोजनाबाट आएको हो। २०९१-२१०० का वर्षहरू सार्वजनिक nepali-datetime डेटासेटबाट थपिएका अनुमानित डेटा हुन्, त्यसैले ती मितिलाई अस्थायी मान्नुहोस्।',
      aboutCredit: 'पात्रो डेटा:',
      dataRange: 'वि.सं. १९७५-२१००',
      browseSource: 'स्रोत हेर्नुहोस्',
      footerTagline: 'नेपाली मिति, शान्त रूपमा।',
      footerNav: 'फुटर नेभिगेसन',
      source: 'स्रोत',
      changelog: 'परिवर्तन विवरण',
      androidApp: 'Android एप',
      discord: 'डिस्कोर्ड',
      license: 'MIT इजाजतपत्र',
      footerCredit: 'खुला स्रोत। नेपालमा निर्मित।',
      footerBuilt: 'Rust र Ratatui ले बनाइएको।',
      makeItYours: 'आफ्नो बनाउनुहोस्',
      close: 'बन्द गर्नुहोस्',
      backToTop: 'माथि जानुहोस्',
      copied: 'प्रतिलिपि भयो',
      theme_catppuccin_mocha: 'Catppuccin Mocha',
      theme_dracula: 'Dracula',
      theme_everforest: 'Everforest',
      theme_gruvbox: 'Gruvbox',
      theme_light: 'उज्यालो',
      theme_nord: 'Nord',
      theme_plain_dark: 'सादा गाढा',
      theme_rose_pine: 'Rosé Pine',
      theme_warm_reading: 'न्यानो पठन',
    },
  };

  const root = document.documentElement;
  const $ = (id) => document.getElementById(id);
  let lang = 'en';
  let toastTimer = 0;

  const tr = (key) => (TEXT[lang] && TEXT[lang][key]) || TEXT.en[key] || key;
  const themeLabel = (id) => tr(`theme_${id.replace(/-/g, '_')}`);
  const meta = document.querySelector('meta[name="description"]');

  function applyLanguage(next, save = true) {
    lang = next === 'ne' ? 'ne' : 'en';
    root.lang = lang;
    if (save) {
      try { localStorage.setItem('npltz-web-lang', lang); } catch {}
    }
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      el.textContent = tr(el.dataset.i18n);
    });
    document.querySelectorAll('[data-i18n-aria]').forEach((el) => {
      el.setAttribute('aria-label', tr(el.dataset.i18nAria));
    });
    document.querySelectorAll('[data-i18n-title]').forEach((el) => {
      el.title = tr(el.dataset.i18nTitle);
    });
    document.querySelectorAll('[data-lang]').forEach((button) => {
      button.setAttribute('aria-pressed', String(button.dataset.lang === lang));
    });
    document.querySelectorAll('.theme-option').forEach((button) => {
      const label = button.querySelector('[data-theme-label]');
      if (label) label.textContent = themeLabel(button.dataset.theme);
    });
    document.title = lang === 'ne'
      ? 'npltz · नेपाली पात्रो टर्मिनलमा'
      : 'npltz · Nepali calendar in your terminal';
    if (meta) meta.content = tr('metaDescription');
    positionThumb();
  }

  function positionThumb() {
    const sw = document.querySelector('.lang-switch');
    if (!sw) return;
    const thumb = sw.querySelector('.lang-thumb');
    const active = sw.querySelector('[data-lang][aria-pressed="true"]');
    if (!thumb || !active) return;
    const swRect = sw.getBoundingClientRect();
    const activeRect = active.getBoundingClientRect();
    const border = parseFloat(getComputedStyle(sw).borderLeftWidth) || 0;
    thumb.style.width = `${activeRect.width}px`;
    thumb.style.transform = `translateX(${activeRect.left - swRect.left - border}px)`;
    sw.classList.add('is-ready');
  }

  function buildThemes() {
    const targets = [$('theme-grid'), $('theme-list')].filter(Boolean);
    targets.forEach((target) => {
      THEMES.forEach(([id, colors]) => {
        const button = document.createElement('button');
        button.type = 'button';
        button.className = 'theme-option';
        button.dataset.theme = id;
        button.setAttribute('aria-pressed', String(root.dataset.theme === id));

        const label = document.createElement('span');
        label.dataset.themeLabel = '';
        label.textContent = themeLabel(id);

        const plate = document.createElement('span');
        plate.className = 'theme-plate';
        plate.setAttribute('aria-hidden', 'true');
        plate.style.background = `linear-gradient(90deg, ${colors[0]} 0 33.33%, ${colors[1]} 33.33% 66.66%, ${colors[2]} 66.66% 100%)`;

        button.append(label, plate);
        button.addEventListener('click', () => setTheme(id));
        target.append(button);
      });
    });
  }

  function setTheme(name, save = true) {
    if (!THEMES.some(([id]) => id === name)) return;
    root.dataset.theme = name;
    if (save) {
      try { localStorage.setItem('npltz-web-theme', name); } catch {}
    }
    document.querySelectorAll('.theme-option').forEach((button) => {
      button.setAttribute('aria-pressed', String(button.dataset.theme === name));
    });
    const themeMeta = document.querySelector('meta[name="theme-color"]');
    if (themeMeta) {
      themeMeta.content = getComputedStyle(root).getPropertyValue('--bg').trim();
    }
  }

  function toast(message) {
    const el = $('toast');
    if (!el) return;
    el.textContent = message;
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => el.classList.remove('show'), 2000);
  }

  function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) {
      return navigator.clipboard.writeText(text);
    }
    return new Promise((resolve, reject) => {
      const area = document.createElement('textarea');
      area.value = text;
      area.setAttribute('readonly', '');
      area.style.cssText = 'position:fixed;left:-9999px;top:0';
      document.body.append(area);
      area.select();
      let ok = false;
      try { ok = document.execCommand('copy'); } catch {}
      area.remove();
      ok ? resolve() : reject(new Error('copy failed'));
    });
  }

  function setupCopy() {
    const markCopied = (button) => {
      const use = button.querySelector('use');
      if (!use) return;
      button.classList.add('copied');
      use.setAttribute('href', '#i-check');
      clearTimeout(button.copyTimer);
      button.copyTimer = window.setTimeout(() => {
        button.classList.remove('copied');
        use.setAttribute('href', '#i-copy');
      }, 1800);
    };
    document.addEventListener('click', (event) => {
      const button = event.target.closest('.copy-btn');
      if (!button) return;
      const code = button.closest('.cmdline')?.querySelector('code');
      if (!code) return;
      const lines = Array.from(code.querySelectorAll('.cmd-line'));
      const text = lines.length
        ? lines.map((line) => line.textContent.trim()).join('\n')
        : code.textContent.trim();
      markCopied(button);
      toast(tr('copied'));
      copyText(text).catch(() => {});
    });
  }

  function setupLanguages() {
    document.querySelectorAll('[data-lang]').forEach((button) => {
      button.addEventListener('click', () => applyLanguage(button.dataset.lang));
    });
    window.addEventListener('resize', () => {
      window.requestAnimationFrame(positionThumb);
    }, { passive: true });
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(positionThumb).catch(() => {});
    }
  }

  function setupMenu() {
    const nav = $('site-nav');
    const toggle = $('menu-toggle');
    if (!nav || !toggle) return;
    const close = () => {
      nav.classList.remove('open');
      toggle.setAttribute('aria-expanded', 'false');
    };
    toggle.addEventListener('click', () => {
      const open = nav.classList.toggle('open');
      toggle.setAttribute('aria-expanded', String(open));
    });
    nav.addEventListener('click', (event) => {
      if (event.target.closest('a')) close();
    });
    document.addEventListener('click', (event) => {
      if (!nav.classList.contains('open')) return;
      if (toggle.contains(event.target) || nav.contains(event.target)) return;
      close();
    });
    document.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && nav.classList.contains('open')) {
        close();
        toggle.focus();
      }
    });
    window.addEventListener('resize', () => {
      if (window.innerWidth > 980) close();
    }, { passive: true });
  }

  function setupDialogs() {
    const dialog = $('theme-dialog');
    const open = $('theme-open');
    if (!dialog || !open) return;
    open.addEventListener('click', () => {
      if (!dialog.open) dialog.showModal();
    });
    dialog.querySelectorAll('.dialog-close').forEach((button) => {
      button.addEventListener('click', () => dialog.close());
    });
    dialog.addEventListener('click', (event) => {
      if (event.target === dialog) dialog.close();
    });
  }

  function setupScroll() {
    const topbar = $('topbar');
    const backTop = $('back-top');
    let scheduled = false;
    const update = () => {
      scheduled = false;
      const top = window.scrollY || document.documentElement.scrollTop || 0;
      const max = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
      if (topbar) topbar.style.setProperty('--progress', String(max ? Math.min(1, top / max) : 0));
      if (backTop) backTop.classList.toggle('show', top > 520);
    };
    const schedule = () => {
      if (scheduled) return;
      scheduled = true;
      window.requestAnimationFrame(update);
    };
    window.addEventListener('scroll', schedule, { passive: true });
    window.addEventListener('resize', schedule, { passive: true });
    if (backTop) backTop.addEventListener('click', () => window.scrollTo(0, 0));
    update();
  }

  function setupActiveNav() {
    const links = Array.from(document.querySelectorAll('.nav a[href^="#"]'));
    if (!links.length || !('IntersectionObserver' in window)) return;
    const byId = new Map(links.map((link) => [link.getAttribute('href').slice(1), link]));
    const clear = () => links.forEach((link) => link.classList.remove('active'));
    const observer = new IntersectionObserver((entries) => {
      entries.forEach((entry) => {
        if (!entry.isIntersecting) return;
        clear();
        byId.get(entry.target.id)?.classList.add('active');
      });
    }, { rootMargin: '-40% 0px -55% 0px' });
    byId.forEach((_, id) => {
      const section = document.getElementById(id);
      if (section) observer.observe(section);
    });
  }

  function setupPreview() {
    const stack = $('preview-stack');
    if (!stack) return;
    const reduce = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)');
    if (reduce && reduce.matches) return;
    const play = () => window.setTimeout(() => stack.classList.add('playing'), 3200);
    if (document.readyState === 'complete') play();
    else window.addEventListener('load', play, { once: true });
  }

  function init() {
    let savedLang = 'en';
    try { savedLang = localStorage.getItem('npltz-web-lang') === 'ne' ? 'ne' : 'en'; } catch {}
    buildThemes();
    setupLanguages();
    setupCopy();
    setupMenu();
    setupDialogs();
    setupScroll();
    setupActiveNav();
    setupPreview();
    applyLanguage(savedLang, false);
    setTheme(root.dataset.theme || 'catppuccin-mocha', false);
    positionThumb();
  }

  init();
})();
