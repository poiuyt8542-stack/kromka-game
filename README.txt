KROMKA — STARTUP INITIALIZATION FIX

Исправлена конкретная ошибка запуска из Chrome Console:
ReferenceError: Cannot access 'houseFloorMat' before initialization.

Причина: houseFloorMat использовался для настройки emissive до объявления const houseFloorMat.
Исправление: настройка emissive перенесена сразу после объявления материала.

Установка в GitHub / Railway:
1. Замените index.html, server.js и package.json файлами из этой папки.
2. Если в проекте используется package-lock.json, выполните npm install в корне проекта и загрузите обновлённый package-lock.json.
3. Сохраните папку assets, если она есть в текущем репозитории (в этой версии она не заменяется).
4. Сделайте Commit и дождитесь успешного деплоя Railway.
5. Откройте игру с жёсткой перезагрузкой Ctrl+Shift+R.

Проверено: JavaScript module syntax, server.js syntax, package.json validity, declaration order of houseFloorMat.
Ограничение: реальный браузерный запуск и Railway deploy не выполнялись в этой среде.
