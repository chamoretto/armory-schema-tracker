window-title = АРСЕНАЛ - ТРЕКЕР СХЕМ
brand-armory = АРСЕНАЛ
brand-tracker = ТРЕКЕР СХЕМ

topbar-shells = ОБОЛОЧКИ
topbar-vault = ХРАНИЛИЩЕ
topbar-armory = АРСЕНАЛ
topbar-cradle = КОЛЫБЕЛЬ
topbar-upgrades = УЛУЧШЕНИЯ
topbar-contracts = КОНТРАКТЫ
topbar-local-save = СОХРАНЕНО ЛОКАЛЬНО
topbar-save-error = ОШИБКА СОХРАНЕНИЯ
topbar-season = СЕЗОН 4 // СИМБИОЗ
topbar-settings-tooltip = Настройки
settings-do-not-check-updates = Не проверять обновления
settings-import-state = Импортировать состояние
settings-export-state = Экспортировать состояние
settings-state-imported = Состояние импортировано
settings-state-exported = Состояние экспортировано
settings-state-import-failed = Ошибка импорта: { $reason }
settings-state-export-failed = Ошибка экспорта: { $reason }
topbar-github-tooltip = Открыть исходный код и поставить звезду, если понравилось приложение
topbar-update = ОБНОВИТЬ
topbar-update-checking = ПРОВЕРКА...
topbar-update-up-to-date = АКТУАЛЬНО
topbar-update-updating = ОБНОВЛЕНИЕ...
topbar-update-restart = ПЕРЕЗАПУСТИТЕ
topbar-update-cargo = ЧЕРЕЗ CARGO
topbar-update-retry = ПОВТОРИТЬ
topbar-update-checking-tooltip = Проверка обновлений...
topbar-update-up-to-date-tooltip = Установлена актуальная версия (v{ $version }) - нажмите, чтобы проверить снова
topbar-update-available-tooltip = Доступно обновление: { $current } -> { $latest } - нажмите, чтобы установить
topbar-update-updating-tooltip = Загрузка и установка обновления...
topbar-update-updated-tooltip = Обновлено до { $version }; перезапустите приложение
topbar-update-cargo-tooltip = Бинарник установлен через cargo; обновите командой: { $command }
topbar-update-failed-tooltip = Не удалось проверить обновления: { $reason }; нажмите, чтобы повторить

language-toggle-tooltip = Язык

header-title = АРСЕНАЛ
header-refresh = ОБНОВЛЕНИЕ: { $time }
header-meta = ТРЕКЕР СХЕМ  //  ЛИСТ V1.3  //  { $count } { $count ->
    [one] ПРЕДМЕТ
    [few] ПРЕДМЕТА
    [many] ПРЕДМЕТОВ
   *[other] ПРЕДМЕТА
}
header-subtitle-prefix = Отслеживайте извлечённые схемы и стандартный запас для своей экипировки. Только для режима
header-subtitle-mode = «Эвакуация».

search-placeholder = Поиск: предметы, моды, импланты
search-shortcut = CTRL+F

kbd-click = КЛИК
kbd-check-x = ГАЛОЧКА / X
kbd-esc = ESC
footer-select-item = выбрать предмет
footer-toggle-schema = переключить схему
footer-search-all = искать по всем категориям
footer-clear-search = очистить поиск
footer-data-credit = ДАННЫЕ: BEM'S SCHEMA CHECKLIST V1.3 + RHEA.SARL  -  НЕОФИЦИАЛЬНЫЙ ФАНАТСКИЙ-ИНСТРУМЕНТ
footer-legal = © Bungie, Inc. Все права защищены. Marathon, логотип Marathon, Bungie и логотип Bungie являются товарными знаками Bungie, Inc. Это неофициальный некоммерческий фанатский инструмент, не связанный с Bungie и не одобренный ею.

category-weapons = ОРУЖИЕ
category-shields_backpacks = ЩИТЫ/РЮКЗАКИ
category-consumables = РАСХОДНИКИ
category-implants = ИМПЛАНТЫ
category-cores = ЯДРА
category-salvage = ВТОРСЫРЬЁ
category-carri = C.A.R.R.I.

sidebar-items = ПРЕДМЕТЫ
sidebar-events = СОБЫТИЯ
sidebar-tracked = ОТСЛЕЖИВАЕМЫЕ ДЛЯ ПОИСКА
sidebar-tracked-empty = Нет активных целей. Выберите предмет и нажмите «ОТСЛЕЖИВАТЬ ДЛЯ ПОИСКА» на панели «ИЗБРАННОЕ».
sidebar-progress = ПРОГРЕСС ТРЕКЕРА
sidebar-progress-copy = Открыто схем: { $unlocked } / { $trackable }
track-select-item = ВЫБЕРИТЕ ПРЕДМЕТ ДЛЯ ОТСЛЕЖИВАНИЯ
track-button = ОТСЛЕЖИВАТЬ ДЛЯ ПОИСКА
track-button-tracked = ОТСЛЕЖИВАЕТСЯ · УБРАТЬ

group-in-rotation = В РОТАЦИИ АРСЕНАЛА
group-unique-meta = { $count } ПРЕДМЕТОВ // БЕЗ СХЕМ
unique-watermark = УНИКАЛЬНЫЕ
group-all-default = ПРЕДМЕТОВ: { $count } · ВСЕ ПО УМОЛЧАНИЮ
group-unlocked-meta = ОТКРЫТО { $unlocked } / { $trackable } · { $total } { $total ->
    [one] ПРЕДМЕТ
    [few] ПРЕДМЕТА
    [many] ПРЕДМЕТОВ
   *[other] ПРЕДМЕТА
}

content-search-results = РЕЗУЛЬТАТЫ ПОИСКА
content-search-meta = Совпадений: { $matches } · категорий: { $categories }
content-no-schemas-tracked = СХЕМЫ НЕ ОТСЛЕЖИВАЮТСЯ
content-category-progress = ОТКРЫТО { $unlocked } / { $trackable }
content-no-results-title = НИЧЕГО НЕ НАЙДЕНО
content-no-results-copy = В Арсенале ничего не найдено по запросу «{ $query }». Попробуйте название предмета, слот, редкость, категорию или регион ключа.
content-clear-search = ОЧИСТИТЬ ПОИСК
content-empty-salvage-title = В РАЗДЕЛЕ УТИЛЯ НЕТ СХЕМ
content-empty-salvage-copy = Вторсырьё не открывается через схемы, поэтому здесь нечего отмечать. В Арсенале для вторсырья есть отдельная вкладка — для улучшений и обмена.
content-empty-carri-title = В C.A.R.R.I. НЕТ СХЕМ
content-empty-carri-copy = Награды события C.A.R.R.I. не отслеживаются через схемы. Эта вкладка повторяет навигацию Арсенала и остаётся пустой, пока нет разблокировок события.
content-rotation-item = ПРЕДМЕТ РОТАЦИИ
card-available-by-default = ПО УМОЛЧАНИЮ

featured-title = ИЗБРАННОЕ
featured-progress = ОТКРЫТО СХЕМ: { $unlocked } / { $trackable }
featured-defaults = ПО УМОЛЧАНИЮ: { $count }
featured-archive = АРХИВ // { $code }
featured-source = ИСТОЧНИК: RHEA.SARL
featured-select-item = ВЫБЕРИТЕ ПРЕДМЕТ
featured-idle-copy = Нажмите на предмет, чтобы открыть его. Переключайте схему значком галочки / X, а кнопкой «ОТСЛЕЖИВАТЬ ДЛЯ ПОИСКА» добавляйте в активные цели.
featured-card-states = СОСТОЯНИЯ КАРТОЧЕК
featured-legend-unlocked-title = СХЕМА ОТКРЫТА
featured-legend-unlocked-copy = Полноцветный предмет с галочкой цвета редкости. У многоуровневых предметов — отдельный значок для каждого уровня.
featured-legend-missing-title = СХЕМА ОТСУТСТВУЕТ
featured-legend-missing-copy = Затемнённый предмет с более тёмной плиткой редкости, светлым X и серой рамкой. Нажмите X, чтобы отметить уровень схемы как извлечённый.
featured-legend-default-title = ДОСТУПНО ПО УМОЛЧАНИЮ
featured-legend-default-copy = Тёмная карточка с диагональной штриховкой. Всегда в наличии — схема не нужна.
featured-summary = Отслеживаемых схем: { $trackable } · предметов по умолчанию: { $defaults } · прогресс сохраняется на этом устройстве

detail-fallback-indexed = Полевое описание для этого предмета пока не проиндексировано.
detail-fallback-not-indexed = Пока нет в индексе схем rhea.sarl. Его всё равно можно отслеживать вручную - отмечайте его значком галочки / X на карточке или кнопкой в панели справа, когда подтвердите открытие в игре.
detail-status-default-title = ДОСТУПНО ПО УМОЛЧАНИЮ
detail-status-default-copy = Всегда в наличии — схема для покупки этого предмета не требуется.
detail-status-all-unlocked-title = ВСЕ СХЕМЫ ОТКРЫТЫ
detail-status-all-unlocked-copy = Все уровни ({ $count }) записаны в трекере.
detail-status-missing-title = СХЕМА ОТСУТСТВУЕТ
detail-status-missing-multi-copy = Вы ещё не открыли ни одного уровня. Используйте кнопки уровней ниже, чтобы отметить открытый.
detail-status-partial-title = ОТКРЫТО УРОВНЕЙ: { $unlocked } / { $count }
detail-status-partial-copy = Переключайте уровни ниже по мере извлечения их схем.
detail-status-unlocked-title = СХЕМА ОТКРЫТА
detail-status-unlocked-copy = Записано в трекере. Предмет отмечен как доступный в вашем Арсенале.
detail-status-missing-single-copy = Вы ещё не открыли эту схему. Нажмите значок X на карточке или кнопку ниже, чтобы отметить её открытой.
detail-rotation-notice = ПО УМОЛЧАНИЮ (В РОТАЦИИ АРСЕНАЛА)
detail-mark-missing-tier = { $tier } — СНЯТЬ
detail-mark-unlocked-tier = { $tier } — ОТКРЫТЬ
detail-mark-missing = ОТМЕТИТЬ КАК ОТСУТСТВУЮЩУЮ
detail-mark-unlocked = ОТМЕТИТЬ КАК ОТКРЫТУЮ
detail-no-schema-required = СХЕМА НЕ ТРЕБУЕТСЯ
detail-description = ОПИСАНИЕ
detail-base-weapon = БАЗОВОЕ ОРУЖИЕ
detail-installed-mods = УСТАНОВЛЕННЫЕ МОДЫ
detail-stat-diff = РАЗНИЦА ХАРАКТЕРИСТИК С БАЗОЙ
detail-stat-same = ХАРАКТЕРИСТИКИ СОВПАДАЮТ С БАЗОЙ
detail-stats = ХАРАКТЕРИСТИКИ
detail-tiers-none-default = ВАРИАНТЫ СХЕМ НЕ ПРОИНДЕКСИРОВАНЫ
detail-tiers-indexed-default = ВАРИАНТЫ СХЕМ ПРОИНДЕКСИРОВАНЫ
detail-tiers-not-indexed = СХЕМА НЕ ПРОИНДЕКСИРОВАНА
detail-tiers-heading = УРОВНИ СХЕМЫ
detail-tiers-copy-none-default = Для этого предмета не проиндексировано вариантов высшего уровня. Стандартный запас всегда доступен без схемы.
detail-tiers-copy-indexed-default = Базовый предмет доступен всегда. Варианты высшего уровня могут встречаться как схемы, но они не ограничивают стандартный запас.
detail-tiers-copy-not-indexed = Этого предмета пока нет в индексе схем rhea.sarl. Его можно отслеживать вручную.
detail-tiers-copy-indexed = Извлеките любой из указанных уровней, чтобы открыть предмет в Арсенале. Отслеживание ведётся по уровням.
detail-credits-tooltip = Кредиты
detail-spawns-heading = ВОЗМОЖНЫЕ МЕСТА ПОЯВЛЕНИЯ
detail-spawns-heading-count = ВОЗМОЖНЫЕ МЕСТА ПОЯВЛЕНИЯ  ·  МЕСТ: { $count }
detail-no-spawn-data = ДАННЫХ О ПОЯВЛЕНИИ ПОКА НЕТ
detail-no-spawn-copy = Отчёты о картах и событиях появятся здесь, как только будут добавлены.

content-hide-missing = СКРЫТЬ НЕДОСТАЮЩИЕ
content-hide-missing-empty-title = НЕТ ОТКРЫТЫХ СХЕМ
content-hide-missing-empty-copy = Фильтр «СКРЫТЬ НЕДОСТАЮЩИЕ» включён, но в этой вкладке пока нет отмеченных схем. Отключите его, чтобы показать недостающие схемы.
content-hide-missing-search-title = НЕТ ОТКРЫТЫХ СОВПАДЕНИЙ
content-hide-missing-search-copy = Среди открытых схем ничего не найдено по запросу «{ $query }», пока включён фильтр «СКРЫТЬ НЕДОСТАЮЩИЕ». Отключите его, чтобы искать среди всех схем.
