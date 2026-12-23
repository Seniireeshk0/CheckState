(() => {
  document.documentElement.classList.add('js-ready');

  // Generate CheckState's signature 12-petal scalloped M3 Expressive badge
  function scallopedPath(cx, cy, r, amp, petals, steps = 120) {
    let d = '';
    for (let i = 0; i <= steps; i++) {
      const a = (i / steps) * Math.PI * 2;
      const rad = r + amp * Math.cos(a * petals);
      const x = cx + Math.cos(a) * rad;
      const y = cy + Math.sin(a) * rad;
      d += (i === 0 ? 'M' : 'L') + x.toFixed(2) + ' ' + y.toFixed(2);
    }
    return d + 'Z';
  }

  for (const id of ['heroFlower', 'simFlowerSvg']) {
    const svg = document.getElementById(id);
    if (!svg) continue;
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('d', scallopedPath(60, 60, 52, 4.4, 12));
    svg.appendChild(path);
  }

  // Translations (EN / UK / RU)
  const dict = {
    en: {
      title: 'CheckState: Portable Pre-Purchase PC Diagnostics',
      navScreens: 'Screenshots',
      navSim: 'Scoring',
      navChecks: 'Features',
      navDownloads: 'Downloads',
      navCta: 'Download',
      heroTitle: 'Check any PC before buying',
      heroLead: 'CheckState runs straight from a USB drive on Windows, Linux, and macOS. It scores battery wear, drive SMART health, enterprise locks, and launches portable stress tools in one window.',
      heroPrimary: 'Download Full Bundle',
      heroSecondary: 'View on GitHub',
      heroMeta: 'v2.1.0 · Full Bundle 111.18 MB · English, Ukrainian, Russian',
      waveText: 'Six parallel hardware probes. Zero installation required.',
      screensTitle: 'Real screens from the app',
      screensLead: 'Every screenshot below is captured live from CheckState v2.1.0 running in English on Windows.',
      shot1Title: 'Transparent 100-point verdict',
      shot1Body: 'CheckState separates unknown values from healthy ones. If Windows blocks access to SMART, TPM, or BitLocker, it offers an elevated administrator scan while keeping your selected language.',
      shot1Cap: 'Battery, storage, hardware, enterprise locks, devices, and security cards expand for full raw details.',
      shot2Title: 'Built-in keyboard and display tests',
      shot2Body: 'Spot dead keys, stuck switches, and bad pixels in seconds. Pressed keys light up violet while tested keys stay green, and the display check cycles through six full-screen solid colors.',
      shot2Cap: 'Also includes quick counts of unique keys pressed and the last registered key.',
      shot3Title: 'Dark mode and portable USB launcher',
      shot3Body: 'CheckState automatically scans nested folders across your PC and USB flash drives to find CrystalDiskInfo, FurMark, CPU-Z, HWMonitor, GPU-Z, and AIDA64. Any missing tool shows a Download button to its official site.',
      shot3Cap: 'Automatic light and dark Material 3 Expressive themes match your environment.',
      shot4Title: 'Fast parallel probes',
      shot4Body: 'Each diagnostic group runs in its own isolated thread and COM apartment. One slow driver never freezes the interface or blocks the remaining checks.',
      shot4Cap: 'Expressive wavy progress and a rotating scalloped badge track progress live.',
      simTitle: 'Try the scoring model',
      simLead: 'Toggle real inspection findings below to see how CheckState calculates its verdict using the exact rules from the desktop app.',
      simBlocked: 'DO NOT BUY / ENTERPRISE LOCK DETECTED',
      vSafe: 'Safe to buy',
      vDiscount: 'Buy, but ask for a discount',
      vSkip: 'Better skip this one',
      nAllOk: 'All 6 checks passed',
      nIssues: (n) => `Issues: ${n}`,
      fBat20: 'Battery wear 20–30%',
      fBat30: 'Battery wear over 30%',
      fSsdWear: 'SSD wear over 30%',
      fSsdErr: 'SMART media errors',
      fMdm: 'MDM / Entra ID / domain lock',
      fDevErr: '3 Device Manager errors',
      checksTitle: 'What CheckState checks',
      checksLead: 'Built strictly read-only so you never alter a seller’s laptop while verifying it.',
      cBatT: 'Battery capacity and cycles',
      cBatD: 'Reads design capacity, full-charge capacity, and cycle count via Windows.Devices.Power with WMI fallback. Desktop PCs without batteries are automatically detected.',
      cDiskT: 'NVMe and SATA SMART health',
      cDiskD: 'Parses NVMe Health Log 02h and SATA READ DATA directly, including wear life for SK hynix SC311/SC401 (0xE9), Kingston SA400 (0xE7), and Samsung SSDs (0xB1).',
      cCorpT: 'Enterprise locks and BitLocker',
      cCorpD: 'Checks MDM registration, Microsoft Entra ID, domain join, workplace accounts, Windows activation, TPM 2.0, and BitLocker encryption state before handover.',
      cCrossT: 'Linux and macOS companion',
      cCrossD: 'Standalone Go binaries open a local browser UI with hardware, battery, SMART (via smartmontools), Secure Boot, FileVault, SIP, MDM/DEP, keyboard, and display tests.',
      cBundleT: 'Portable tools included in the Full Bundle',
      cBundleD: 'Extract once onto one USB flash drive to inspect Windows, Linux, or macOS. Drop portable AIDA64 into any subfolder on your PC or USB drive and CheckState finds it automatically.',
      dlTitle: 'Download CheckState v2.1.0',
      dlLead: 'Choose the complete USB archive with every portable tool, or grab a standalone binary for your platform.',
      bundleTitle: 'Full Check Bundle (Windows, Linux, macOS)',
      bundleDesc: 'CheckState for Windows (x64 & x86), Linux (x64 & ARM64), and macOS (Intel & Apple Silicon), plus CrystalDiskInfo, FurMark, GPU-Z, CPU-Z, and HWMonitor. Unpack onto one USB drive and inspect any machine.',
      bundleFiles: 'CheckState-Full-Bundle.zip · English, Ukrainian, and Russian built in',
      bundleBtn: 'Download ZIP',
      dlWin64T: 'Windows x64',
      dlWin64D: 'Standalone CheckState.exe for 64-bit Windows 10 and 11.',
      dlWin86T: 'Windows x86',
      dlWin86D: 'Standalone CheckState-x86.exe for older 32-bit Windows systems.',
      dlLinuxT: 'Linux (x64 & ARM64)',
      dlLinuxD: 'CheckState-Linux.zip with executable permissions preserved for both architectures.',
      dlMacT: 'macOS (Intel & Apple Silicon)',
      dlMacD: 'CheckState-macOS.zip companion binaries (unsigned build).',
      dlAction: 'Download',
      frTitle: 'First launch on Windows',
      frLead: 'CheckState is free and open-source without a paid code-signing certificate. Windows shows a standard SmartScreen notice for any new unsigned app; that is completely normal.',
      ssHeading: 'Windows protected your PC',
      ssBody: 'Microsoft Defender SmartScreen prevented an unrecognized app from starting. Running this app might put your PC at risk.',
      ssMore: 'More info',
      ssAppLbl: 'App:',
      ssPubLbl: 'Publisher:',
      ssUnknown: 'Unknown publisher',
      ssRunAnyway: 'Run anyway',
      ssDontRun: 'Don’t run',
      frStep1T: 'Open the details',
      frStep1D: 'If you downloaded the ZIP archive, extract it first. Run CheckState.exe, and when this window appears, click the highlighted «More info» link.',
      frStep2T: 'Confirm launch',
      frStep2D: 'Click the highlighted «Run anyway» button. Windows remembers your choice for this file, so this notice will not keep coming back.',
      frTrust: 'Why is this safe? CheckState works strictly read-only, never installs background services, and never modifies system files. You can inspect every line of source code yourself.',
      frTrustBtn: 'Inspect source on GitHub',
      dlModalTitle: 'Download started: first launch on Windows',
      dlModalSub: 'Windows shows SmartScreen for any free open-source .exe without a paid certificate. It is completely safe and read-only.',
      dlModalOk: 'Got it',
      faqTitle: 'Common questions',
      faqLead: 'Key details to keep in mind before testing a used laptop or desktop.',
      q1: 'Why does CheckState ask for administrator rights?',
      a1: 'Standard Windows accounts can restrict direct NVMe/SATA SMART reads, TPM details, and BitLocker status. CheckState asks once to re-run the inspection elevated in the same language, and never writes to your drives.',
      q2: 'Can it detect Windows Autopilot offline?',
      a2: 'No tool can completely rule out Autopilot enrollment offline. CheckState checks local MDM, Microsoft Entra ID, domain join, and workplace accounts, and reminds you to test initial setup with internet access before paying.',
      q3: 'How do I run the macOS or Linux builds?',
      a3: 'Unzip the archive and run the binary matching your CPU. On macOS the build is unsigned, so if Gatekeeper blocks it run <code>xattr -d com.apple.quarantine CheckState-darwin-*</code>. Install smartmontools for detailed SMART data.',
      q4: 'How do I switch between English, Ukrainian, and Russian?',
      a4: 'Click the language button in the top bar of the app or website at any time. You can also launch the Windows app with <code>--lang en</code>, <code>--lang uk</code>, or <code>--lang ru</code>.',
      footerTag: 'Open hardware inspection built for USB drives and offline checks.',
      footerReleases: 'Releases',
      footerFont: 'Material 3 Expressive · Manrope & Noto Sans',
    },
    uk: {
      title: 'CheckState: Портативна перевірка ПК перед покупкою',
      navScreens: 'Скріншоти',
      navSim: 'Оцінка',
      navChecks: 'Функції',
      navDownloads: 'Завантажити',
      navCta: 'Завантажити',
      heroTitle: 'Перевір ПК до покупки',
      heroLead: 'CheckState запускається прямо з флешки на Windows, Linux і macOS. Оцінює знос батареї, SMART диска, корпоративні прив’язки та запускає портативні утиліти в одному вікні.',
      heroPrimary: 'Повний архів із утилітами',
      heroSecondary: 'Відкрити GitHub',
      heroMeta: 'v2.1.0 · Повний архів 111.18 МБ · Англійська, українська, російська',
      waveText: 'Шість паралельних перевірок. Жодного встановлення.',
      screensTitle: 'Справжні екрани програми',
      screensLead: 'Усі скріншоти зняті з CheckState v2.1.0 англійською мовою на Windows.',
      shot1Title: 'Прозорий вердикт зі 100 балів',
      shot1Body: 'CheckState відрізняє відсутні дані від справних. Якщо Windows обмежує доступ до SMART, TPM або BitLocker, програма запропонує запуск від адміністратора на вашій мові.',
      shot1Cap: 'Картки батареї, диска, заліза, прив’язок, пристроїв і безпеки розгортаються до деталей.',
      shot2Title: 'Вбудовані тести клавіатури та екрана',
      shot2Body: 'Миттєво знаходьте неробочі клавіші та биті пікселі. Затиснуті клавіші підсвічуються фіолетовим, перевірені стають зеленими, а тест екрана перемикає 6 кольорів.',
      shot2Cap: 'Показує кількість унікальних клавіш і останню натиснуту кнопку.',
      shot3Title: 'Темна тема й лаунчер із флешки',
      shot3Body: 'CheckState автоматично сканує вкладені папки на ПК та USB-флешках і знаходить CrystalDiskInfo, FurMark, CPU-Z, HWMonitor, GPU-Z та AIDA64. Для відсутніх є кнопка завантаження з офіційного сайту.',
      shot3Cap: 'Світла й темна теми Material 3 Expressive адаптуються до вашого оточення.',
      shot4Title: 'Швидке паралельне сканування',
      shot4Body: 'Кожна група працює в окремому потоці та COM-квартирі. Повільний драйвер не блокує інтерфейс і не заважає іншим перевіркам.',
      shot4Cap: 'Волнистий індикатор і фірмова квітка показують прогрес наживо.',
      simTitle: 'Перевірте логіку оцінки',
      simLead: 'Вмикайте реальні знахідки нижче, щоб побачити, як CheckState формує бал і вердикт за правилами самої програми.',
      simBlocked: 'НЕ БРАТИ / КОРПОРАТИВНЕ БЛОКУВАННЯ',
      vSafe: 'Можна сміливо брати',
      vDiscount: 'Брати, але просити знижку',
      vSkip: 'Краще відмовитися',
      nAllOk: 'Усі 6 перевірок пройдено',
      nIssues: (n) => `Зауважень: ${n}`,
      fBat20: 'Знос батареї 20–30%',
      fBat30: 'Знос батареї понад 30%',
      fSsdWear: 'Знос SSD понад 30%',
      fSsdErr: 'Помилки носія SMART',
      fMdm: 'MDM / Entra ID / домен',
      fDevErr: '3 помилки в Диспетчері пристроїв',
      checksTitle: 'Що перевіряє CheckState',
      checksLead: 'Програма працює лише на читання, щоб нічого не змінювати на пристрої продавця.',
      cBatT: 'Ємність батареї й цикли',
      cBatD: 'Зчитує проєктну й повну ємність та кількість циклів через Windows.Devices.Power із резервом WMI. Стаціонарні ПК без батареї визначаються автоматично.',
      cDiskT: 'SMART для NVMe та SATA',
      cDiskD: 'Читає журнал NVMe 02h і SATA READ DATA напряму, включно з ресурсом SK hynix SC311/SC401 (0xE9), Kingston SA400 (0xE7) та Samsung SSD (0xB1).',
      cCorpT: 'Корпоративні прив’язки й BitLocker',
      cCorpD: 'Перевіряє MDM, Microsoft Entra ID, домен, робочий акаунт, активацію Windows, TPM 2.0 і стан шифрування BitLocker.',
      cCrossT: 'Компаньйон для Linux і macOS',
      cCrossD: 'Окремі бінарники на Go відкривають локальний інтерфейс у браузері: залізо, батарея, SMART (через smartmontools), Secure Boot, FileVault, SIP, MDM/DEP, клавіатура та екран.',
      cBundleT: 'Утиліти у повному архіві',
      cBundleD: 'Розпакуйте один раз на флешку для перевірки Windows, Linux або macOS. Портативну AIDA64 можна залишити в будь-якій підпапці на ПК чи флешці, і CheckState знайде її сам.',
      dlTitle: 'Завантажити CheckState v2.1.0',
      dlLead: 'Оберіть повний USB-архів з усіма портативними програмами або окремий файл для вашої ОС.',
      bundleTitle: 'Повний набір перевірки (Windows, Linux, macOS)',
      bundleDesc: 'CheckState для Windows (x64 і x86), Linux (x64 і ARM64) та macOS (Intel і Apple Silicon), а також CrystalDiskInfo, FurMark, GPU-Z, CPU-Z і HWMonitor. Розпакуйте на одну флешку й перевіряйте будь-який комп’ютер.',
      bundleFiles: 'CheckState-Full-Bundle.zip · Англійська, українська та російська всередині',
      bundleBtn: 'Завантажити ZIP',
      dlWin64T: 'Windows x64',
      dlWin64D: 'Окремий CheckState.exe для 64-бітних Windows 10 і 11.',
      dlWin86T: 'Windows x86',
      dlWin86D: 'Окремий CheckState-x86.exe для старіших 32-бітних систем Windows.',
      dlLinuxT: 'Linux (x64 та ARM64)',
      dlLinuxD: 'CheckState-Linux.zip зі збереженими правами запуску для обох архітектур.',
      dlMacT: 'macOS (Intel та Apple Silicon)',
      dlMacD: 'CheckState-macOS.zip для Mac (збірка без підпису Apple).',
      dlAction: 'Завантажити',
      frTitle: 'Перший запуск на Windows',
      frLead: 'CheckState безкоштовний і з відкритим кодом, без платного сертифіката підпису. Windows показує стандартне вікно SmartScreen для будь-якого нового непідписаного .exe, і це абсолютно нормально.',
      ssHeading: 'Система Windows захистила ваш ПК',
      ssBody: 'Фільтр SmartScreen у Microsoft Defender запобіг запуску нерозпізнаної програми, яка може наразити комп’ютер на ризик.',
      ssMore: 'Докладніше',
      ssAppLbl: 'Програма:',
      ssPubLbl: 'Видавець:',
      ssUnknown: 'Невідомий видавець',
      ssRunAnyway: 'Виконати в будь-якому разі',
      ssDontRun: 'Не виконувати',
      frStep1T: 'Відкрийте деталі',
      frStep1D: 'Якщо ви завантажили ZIP-архів, спочатку розпакуйте його. Запустіть CheckState.exe і натисніть підсвічене посилання «Докладніше».',
      frStep2T: 'Підтвердіть запуск',
      frStep2D: 'Далі натисніть підсвічену кнопку «Виконати в будь-якому разі». Windows запам’ятає вибір для цього файлу й більше не турбуватиме.',
      frTrust: 'Чому це безпечно? CheckState працює лише на читання, не встановлює фонових служб і нічого не змінює в системі. Весь вихідний код відкритий на GitHub.',
      frTrustBtn: 'Переглянути код на GitHub',
      dlModalTitle: 'Завантаження почалося: перший запуск на Windows',
      dlModalSub: 'Windows показує SmartScreen для будь-якого нового безкоштовного .exe без платного сертифіката. Це безпечно, програма працює лише на читання.',
      dlModalOk: 'Зрозуміло',
      faqTitle: 'Часті запитання',
      faqLead: 'Корисні деталі перед перевіркою вживаного ноутбука або ПК.',
      q1: 'Навіщо CheckState запитує права адміністратора?',
      a1: 'Звичайний обліковий запис Windows може блокувати пряме читання SMART, TPM і BitLocker. CheckState один раз запропонує перезапустити сканування з правами адміністратора на обраній мові й нічого не записує на диск.',
      q2: 'Чи може програма виявити Windows Autopilot офлайн?',
      a2: 'Жодна програма не виключить Autopilot без інтернету. CheckState перевіряє MDM, Entra ID, домен і робочі акаунти, а також нагадує перевірити первинне налаштування з інтернетом до оплати.',
      q3: 'Як запустити збірки для macOS або Linux?',
      a3: 'Розпакуйте архів і запустіть файл під ваш процесор. На macOS збірка не підписана, тому за потреби виконайте <code>xattr -d com.apple.quarantine CheckState-darwin-*</code>. Для SMART установіть smartmontools.',
      q4: 'Як перемкнути мову між EN, UK і RU?',
      a4: 'Натисніть кнопку мови у верхній панелі програми або сайту. Також Windows-версію можна запускати з параметрами <code>--lang en</code>, <code>--lang uk</code> або <code>--lang ru</code>.',
      footerTag: 'Відкрита перевірка заліза для флешки та офлайн-діагностики.',
      footerReleases: 'Релізи',
      footerFont: 'Material 3 Expressive · Manrope і Noto Sans',
    },
    ru: {
      title: 'CheckState: Портативная проверка ПК перед покупкой',
      navScreens: 'Скриншоты',
      navSim: 'Оценка',
      navChecks: 'Функции',
      navDownloads: 'Скачать',
      navCta: 'Скачать',
      heroTitle: 'Проверь ПК до покупки',
      heroLead: 'CheckState запускается прямо с флешки на Windows, Linux и macOS. Оценивает износ батареи, SMART диска, корпоративные привязки и запускает портативные утилиты в одном окне.',
      heroPrimary: 'Полный архив с утилитами',
      heroSecondary: 'Открыть GitHub',
      heroMeta: 'v2.1.0 · Полный архив 111.18 МБ · Английский, украинский, русский',
      waveText: 'Шесть параллельных проверок. Без установки.',
      screensTitle: 'Реальные экраны программы',
      screensLead: 'Все скриншоты сняты с CheckState v2.1.0 на английском языке в Windows.',
      shot1Title: 'Прозрачный вердикт из 100 баллов',
      shot1Body: 'CheckState отличает отсутствующие данные от исправных. Если Windows ограничивает доступ к SMART, TPM или BitLocker, программа предложит запуск от администратора на выбранном языке.',
      shot1Cap: 'Карточки батареи, диска, железа, привязок, устройств и безопасности раскрываются с деталями.',
      shot2Title: 'Встроенные тесты клавиатуры и экрана',
      shot2Body: 'Моментально находите неработающие клавиши и битые пиксели. Зажатые клавиши светятся фиолетовым, проверенные становятся зелёными, а тест экрана переключает 6 цветов.',
      shot2Cap: 'Считает уникальные нажатые клавиши и показывает последнюю зарегистрированную кнопку.',
      shot3Title: 'Тёмная тема и лаунчер с флешки',
      shot3Body: 'CheckState автоматически сканирует вложенные папки на ПК и USB-флешках и находит CrystalDiskInfo, FurMark, CPU-Z, HWMonitor, GPU-Z и AIDA64. Для отсутствующих есть кнопка скачивания с официального сайта.',
      shot3Cap: 'Светлая и тёмная темы Material 3 Expressive подстраиваются под ваше окружение.',
      shot4Title: 'Быстрое параллельное сканирование',
      shot4Body: 'Каждая группа работает в своём потоке и COM-квартире. Медленный драйвер не замораживает интерфейс и не мешает остальным проверкам.',
      shot4Cap: 'Волнистый индикатор и фирменный цветок показывают прогресс в реальном времени.',
      simTitle: 'Проверьте логику оценки',
      simLead: 'Включайте реальные находки ниже, чтобы увидеть, как CheckState считает балл и вердикт по точным правилам десктоп-приложения.',
      simBlocked: 'НЕ БРАТЬ / КОРПОРАТИВНАЯ БЛОКИРОВКА',
      vSafe: 'Можно смело брать',
      vDiscount: 'Брать, но просить скидку',
      vSkip: 'Лучше отказаться',
      nAllOk: 'Все 6 проверок пройдены',
      nIssues: (n) => `Замечаний: ${n}`,
      fBat20: 'Износ батареи 20–30%',
      fBat30: 'Износ батареи свыше 30%',
      fSsdWear: 'Износ SSD свыше 30%',
      fSsdErr: 'Ошибки носителя SMART',
      fMdm: 'MDM / Entra ID / домен',
      fDevErr: '3 ошибки в Диспетчере устройств',
      checksTitle: 'Что проверяет CheckState',
      checksLead: 'Программа работает строго на чтение, чтобы ничего не менять на ноутбуке продавца.',
      cBatT: 'Ёмкость батареи и циклы',
      cBatD: 'Считывает проектную и полную ёмкость и циклы зарядки через Windows.Devices.Power с резервом WMI. Стационарные ПК без батареи определяются автоматически.',
      cDiskT: 'SMART для NVMe и SATA',
      cDiskD: 'Читает журнал NVMe 02h и SATA READ DATA напрямую, включая ресурс SK hynix SC311/SC401 (0xE9), Kingston SA400 (0xE7) и Samsung SSD (0xB1).',
      cCorpT: 'Корпоративные привязки и BitLocker',
      cCorpD: 'Проверяет MDM, Microsoft Entra ID, домен, рабочий аккаунт, активацию Windows, TPM 2.0 и статус шифрования BitLocker.',
      cCrossT: 'Компаньон для Linux и macOS',
      cCrossD: 'Отдельные бинарники на Go открывают локальный интерфейс в браузере: железо, батарея, SMART (через smartmontools), Secure Boot, FileVault, SIP, MDM/DEP, клавиатура и экран.',
      cBundleT: 'Утилиты в полном архиве',
      cBundleD: 'Распакуйте один раз на флешку для проверки Windows, Linux или macOS. Портативную AIDA64 можно оставить в любой подпапке на ПК или флешке, и CheckState найдёт её сам.',
      dlTitle: 'Скачать CheckState v2.1.0',
      dlLead: 'Выберите полный USB-архив со всеми дополнительными программами или отдельный файл для вашей ОС.',
      bundleTitle: 'Полный набор проверки (Windows, Linux, macOS)',
      bundleDesc: 'CheckState для Windows (x64 и x86), Linux (x64 и ARM64) и macOS (Intel и Apple Silicon), а также CrystalDiskInfo, FurMark, GPU-Z, CPU-Z и HWMonitor. Распакуйте на одну флешку и проверяйте любой компьютер.',
      bundleFiles: 'CheckState-Full-Bundle.zip · Английский, украинский и русский внутри',
      bundleBtn: 'Скачать ZIP',
      dlWin64T: 'Windows x64',
      dlWin64D: 'Отдельный CheckState.exe для 64-битных Windows 10 и 11.',
      dlWin86T: 'Windows x86',
      dlWin86D: 'Отдельный CheckState-x86.exe для старых 32-битных систем Windows.',
      dlLinuxT: 'Linux (x64 и ARM64)',
      dlLinuxD: 'CheckState-Linux.zip с сохранёнными правами запуска для обеих архитектур.',
      dlMacT: 'macOS (Intel и Apple Silicon)',
      dlMacD: 'CheckState-macOS.zip для Mac (сборка без подписи Apple).',
      dlAction: 'Скачать',
      frTitle: 'Первый запуск на Windows',
      frLead: 'CheckState бесплатный и с открытым кодом, без платного сертификата подписи. Windows показывает стандартное окно SmartScreen для любого нового неподписанного .exe, и это абсолютно нормально.',
      ssHeading: 'Система Windows защитила ваш компьютер',
      ssBody: 'Фильтр SmartScreen в Microsoft Defender предотвратил запуск неопознанного приложения, которое может подвергнуть компьютер риску.',
      ssMore: 'Подробнее',
      ssAppLbl: 'Приложение:',
      ssPubLbl: 'Издатель:',
      ssUnknown: 'Неизвестный издатель',
      ssRunAnyway: 'Выполнить в любом случае',
      ssDontRun: 'Не выполнять',
      frStep1T: 'Откройте подробности',
      frStep1D: 'Если вы скачали ZIP-архив, сначала распакуйте его. Запустите CheckState.exe и нажмите подсвеченную ссылку «Подробнее».',
      frStep2T: 'Подтвердите запуск',
      frStep2D: 'Затем нажмите подсвеченную кнопку «Выполнить в любом случае». Windows запомнит ваш выбор для этого файла, и окно больше не появится.',
      frTrust: 'Почему это безопасно? CheckState работает строго на чтение, не ставит фоновых служб и ничего не меняет в системе. Весь исходный код открыт на GitHub.',
      frTrustBtn: 'Посмотреть код на GitHub',
      dlModalTitle: 'Загрузка началась: первый запуск на Windows',
      dlModalSub: 'Windows показывает SmartScreen для любого нового бесплатного .exe без платного сертификата. Это безопасно, программа работает строго на чтение.',
      dlModalOk: 'Понятно',
      faqTitle: 'Частые вопросы',
      faqLead: 'Важные детали перед проверкой б/у ноутбука или ПК.',
      q1: 'Зачем CheckState просит права администратора?',
      a1: 'Обычный аккаунт Windows может ограничивать прямое чтение SMART, TPM и BitLocker. CheckState один раз предложит перезапустить проверку от администратора на выбранном языке и ничего не записывает на диски.',
      q2: 'Может ли программа обнаружить Windows Autopilot офлайн?',
      a2: 'Ни одна программа не исключит Autopilot без интернета. CheckState проверяет MDM, Entra ID, домен и рабочие аккаунты и напоминает проверить первичную настройку с интернетом до оплаты.',
      q3: 'Как запустить сборки для macOS или Linux?',
      a3: 'Распакуйте архив и запустите файл под ваш процессор. На macOS сборка без подписи, поэтому при блокировке выполните <code>xattr -d com.apple.quarantine CheckState-darwin-*</code>. Для SMART установите smartmontools.',
      q4: 'Как переключить язык между EN, UK и RU?',
      a4: 'Нажмите кнопку языка в верхней панели программы или сайта. Также Windows-версию можно запускать с флагами <code>--lang en</code>, <code>--lang uk</code> или <code>--lang ru</code>.',
      footerTag: 'Открытая проверка железа для флешки и офлайн-диагностики.',
      footerReleases: 'Релизы',
      footerFont: 'Material 3 Expressive · Manrope и Noto Sans',
    },
  };

  const langs = ['en', 'uk', 'ru'];
  let lang = localStorage.getItem('cs-site-lang');
  if (!langs.includes(lang)) {
    const nav = (navigator.language || '').toLowerCase();
    lang = nav.startsWith('uk') ? 'uk' : nav.startsWith('ru') ? 'ru' : 'en';
  }

  // Live Score Simulator (exact src/model.rs rules)
  const simState = { bat20: false, bat30: false, ssdWear: false, ssdErr: false, mdm: false, devErr: false };
  const simScoreEl = document.getElementById('simScore');
  const simVerdictEl = document.getElementById('simVerdict');
  const simNotesEl = document.getElementById('simNotes');
  const simAlertEl = document.getElementById('simAlert');
  const simFlowerEl = document.getElementById('simFlower');

  function updateSim() {
    const t = dict[lang];
    let penalty = 0;
    let issues = 0;
    let stop = false;
    if (simState.bat30) { penalty += 25; issues++; }
    else if (simState.bat20) { penalty += 10; issues++; }
    if (simState.ssdErr) { penalty += 30; issues++; stop = true; }
    else if (simState.ssdWear) { penalty += 15; issues++; }
    if (simState.mdm) { penalty += 50; issues++; }
    if (simState.devErr) { penalty += 30; issues += 3; }

    const score = Math.max(1, 100 - penalty);
    simScoreEl.textContent = String(score);
    simAlertEl.hidden = !simState.mdm;

    simFlowerEl.classList.remove('is-bad', 'is-warn');
    if (simState.mdm || score < 70 || stop) {
      simVerdictEl.textContent = t.vSkip;
      simFlowerEl.classList.add('is-bad');
    } else if (issues > 0 || score < 90) {
      simVerdictEl.textContent = t.vDiscount;
      simFlowerEl.classList.add('is-warn');
    } else {
      simVerdictEl.textContent = t.vSafe;
    }

    simNotesEl.textContent = issues === 0 ? t.nAllOk : t.nIssues(issues);

    simFlowerEl.classList.remove('pulse');
    void simFlowerEl.offsetWidth;
    simFlowerEl.classList.add('pulse');
    setTimeout(() => simFlowerEl.classList.remove('pulse'), 320);
  }

  document.querySelectorAll('.sim-toggle').forEach((btn) => {
    btn.addEventListener('click', () => {
      const flag = btn.dataset.flag;
      simState[flag] = !simState[flag];
      if (flag === 'bat30' && simState.bat30) simState.bat20 = false;
      if (flag === 'bat20' && simState.bat20) simState.bat30 = false;
      if (flag === 'ssdErr' && simState.ssdErr) simState.ssdWear = false;
      if (flag === 'ssdWear' && simState.ssdWear) simState.ssdErr = false;
      document.querySelectorAll('.sim-toggle').forEach((b) => {
        b.setAttribute('aria-pressed', String(simState[b.dataset.flag]));
      });
      updateSim();
    });
  });

  function applyLang() {
    const t = dict[lang];
    document.documentElement.lang = lang;
    document.title = t.title;
    document.getElementById('langBtn').textContent = lang.toUpperCase();
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.dataset.i18n;
      const val = t[key];
      if (typeof val === 'string') {
        if (val.includes('<code>')) el.innerHTML = val;
        else el.textContent = val;
      }
    });
    updateSim();
  }

  document.getElementById('langBtn').addEventListener('click', () => {
    lang = langs[(langs.indexOf(lang) + 1) % langs.length];
    localStorage.setItem('cs-site-lang', lang);
    // Post-download Windows SmartScreen guide modal
  const dlModal = document.getElementById('downloadModal');
  if (dlModal && typeof dlModal.showModal === 'function') {
    document.querySelectorAll('a[data-win-download]').forEach((link) => {
      link.addEventListener('click', () => {
        setTimeout(() => {
          if (!dlModal.open) dlModal.showModal();
        }, 120);
      });
    });
    document.getElementById('dlModalClose')?.addEventListener('click', () => dlModal.close());
    document.getElementById('dlModalOk')?.addEventListener('click', () => dlModal.close());
    dlModal.addEventListener('click', (e) => {
      if (e.target === dlModal) dlModal.close();
    });
  }

  applyLang();
  });

  // Theme toggle
  const savedTheme = localStorage.getItem('cs-site-theme');
  const startDark = savedTheme ? savedTheme === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
  const themeIcon = document.getElementById('themeIcon');

  function setTheme(dark) {
    document.body.classList.toggle('dark', dark);
    localStorage.setItem('cs-site-theme', dark ? 'dark' : 'light');
    themeIcon.innerHTML = dark
      ? '<circle cx="12" cy="12" r="4.5"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41"/>'
      : '<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/>';
  }

  setTheme(startDark);
  document.getElementById('themeBtn').addEventListener('click', () => {
    setTheme(!document.body.classList.contains('dark'));
  });

  // Staggered scroll reveals (also reveals elements above viewport on jump)
  const revealEls = Array.from(document.querySelectorAll('[data-reveal]'));
  function revealVisible() {
    const cutoff = window.innerHeight + 40;
    revealEls.forEach((el) => {
      if (el.classList.contains('is-visible')) return;
      if (el.getBoundingClientRect().top <= cutoff) {
        el.classList.add('is-visible');
      }
    });
  }
  if ('IntersectionObserver' in window) {
    const io = new IntersectionObserver((entries) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) {
          entry.target.classList.add('is-visible');
          io.unobserve(entry.target);
        }
      });
    }, { threshold: 0.05, rootMargin: '0px 0px -10px 0px' });
    revealEls.forEach((el, i) => {
      el.style.transitionDelay = `${(i % 4) * 50}ms`;
      io.observe(el);
    });
    window.addEventListener('scroll', revealVisible, { passive: true });
    window.addEventListener('hashchange', () => setTimeout(revealVisible, 60));
    revealVisible();
  } else {
    revealEls.forEach((el) => el.classList.add('is-visible'));
  }

  // Post-download Windows SmartScreen guide modal
  const dlModal = document.getElementById('downloadModal');
  if (dlModal && typeof dlModal.showModal === 'function') {
    document.querySelectorAll('a[data-win-download]').forEach((link) => {
      link.addEventListener('click', () => {
        setTimeout(() => {
          if (!dlModal.open) dlModal.showModal();
        }, 120);
      });
    });
    document.getElementById('dlModalClose')?.addEventListener('click', () => dlModal.close());
    document.getElementById('dlModalOk')?.addEventListener('click', () => dlModal.close());
    dlModal.addEventListener('click', (e) => {
      if (e.target === dlModal) dlModal.close();
    });
  }

  applyLang();
})();
