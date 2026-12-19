# Локальная печать этикеток

Исследована arm64-часть libjcPrinterSdk.dylib. Указаны виртуальные адреса библиотеки. В установленном Ghidra отсутствует нативный декомпилятор macOS, поэтому native_function_pseudocode использовал встроенный декомпилятор Craft Anything. Сверка команд отдельных моделей по открытым описаниям ниже. Исходная программа и её библиотеки не нужны для печати.

0x1cd0f8 получает обнаруженное устройство, 0x1cd528 выбирает характеристику, 0x1ccddc проверяет состояние и передаёт данные. Драйвер просматривает сервисы, подписывается на уведомления и сначала ждёт подтверждение C2. По 0xc8980 задание делится на страницы. В 0xb6208 идут высота, ширина и количество в таком порядке. 0x1bf77c и 0x1beb8c готовят однокрасочные строки. Номера строк и размеры передаются старшим байтом вперёд. Для 84 после номера идёт только число повторов. Для D и B1 после E3 опрашивается A3 до достижения счётчика страниц, затем F3. В B21 V1 опрашивается F3. Сбой связи не вызывает повторную отправку изображения.

- Bluetooth / write without response — 1  (function 0x1ccddc)
- Bluetooth / connected state — 2  (function 0x1ccddc)
- Bluetooth / service UUIDs — E7810A71-73AE-499D-8C15-FAA9AEF0C3F2 0000E0FF-3C17-D293-8E48-14FE2E4DA212 49535343-FE7D-4AE5-8FA9-9FAFD205E455  (function 0x1cd528 / strings 0x200b15–0x200b5f)
- Bluetooth / characteristics — BEF8D6C9-9C21-4C9E-B632-BD58C1009F9F FFE1 49535343-8841-43F4-A8D4-ECBE34729BB3  (function 0x1cd528 / strings 0x200b84–0x200bae)
- Bluetooth / connect — 03 + C1 01 01  (function 0xb4c98)
- Bluetooth / scan — 9 s (estimated)
- Bluetooth / row pacing — 10 ms (estimated)
- Packet / header — 55 55  (function 0xb469c)
- Packet / tail — AA AA  (function 0xb469c)
- Packet / payload limit — 255 bytes (function 0xb469c)
- Packet / checksum — XOR(command,length,data)  (function 0x1be0a0 + 0xb469c)
- Packet / density — 0x21  (function 0xb908c)
- Packet / media — 0x23  (function 0xba780)
- Packet / start — 0x01  (function 0xb52a0)
- Packet / page — 0x03  (function 0xb59a8)
- Packet / size — 0x13  (function 0xb6208)
- Packet / blank — 0x84  (function 0xbfb3c)
- Packet / bitmap — 0x85  (function 0xbfb3c)
- Packet / pageEnd — 0xE3  (function 0xc4714)
- Packet / status — 0xA3  (function 0xce708)
- Packet / end — 0xF3  (function 0xc4eec)
- Packet / bitmap data — row BE16, three counts, repeat, MSB first bits  (function 0x1beb8c + 0x1bf77c and https://github.com/MultiMote/niimbluelib/blob/main/src/packets/packet_generator.ts)
- Packet / counts — floor(head pixels / 24) bytes per part, else 0 low high  (https://github.com/MultiMote/niimbluelib/blob/main/src/utils/utils.ts)
- Packet / media ids — 1 gaps, 2 mark, 3 continuous, 5 transparent  (https://github.com/MultiMote/niimbluelib/blob/main/src/packets/enumerations.ts)
- Packet / reply ids — C2 31 33 02 30 04 14 16 E4 B3 F4 / error DB  (https://github.com/MultiMote/niimbluelib/blob/main/src/packets/commands.ts)
- Print / B1 start/size — 7/6 bytes  (https://printers.niim.blue/interfacing/print-tasks/)
- Print / B21 V1 start/size — 1/4 bytes, 86 every 200 rows  (https://printers.niim.blue/interfacing/print-tasks/)
- Print / D11/D110 start/size — 1/4 bytes, 20 clear, 15 quantity  (https://printers.niim.blue/interfacing/print-tasks/)
- Print / V3 start/size — 2/6 bytes  (function 0xb52a0 + 0xb6208)
- Print / resolution — 203 dpi (https://github.com/MultiMote/niimbluelib/blob/main/src/printer_models.ts)
- Print / width B — 384 dots (estimated)
- Print / width D — 96 dots (estimated)
- Print / density B — 1–5, default 3  (https://github.com/MultiMote/niimbluelib/blob/main/src/printer_models.ts)
- Print / threshold — 150  (estimated)
- Print / label — 48 × 30 mm  (estimated)
- Print / raster — round(mm × 203 / 25.4), width rounded up to 8, limited to head  (estimated)
- Gallery / categories — /materialIndCat/list  (App string 0x168d040)
- Gallery / materials — /materialLib/page  (App string 0x1652f60)
- Gallery / templates — /industryTemplate/page  (App string 0x16aa1d0)

Адреса галереи найдены в App.framework без прямых ссылок на Dart-функции. Это признаки удалённого каталога. Наличие локальных копий не подтверждено. Программа импортирует пользовательский экспорт. Параметры интерфейса и рисунки созданы самостоятельно. Профили требуют проверки на устройстве.

## Проверка связи

- notify / write flags — 0x10 / 0x04 (function 0x1cd528, instructions 0x1cd780–0x1cd79c)
- initial read when supported — True (function 0x1cd528, instruction 0x1cd6f0)
- model query and reply — 40 08 / 48 (https://github.com/MultiMote/niimbluelib/blob/main/src/packets/commands.ts and enumerations.ts)
- basic status and reply — DC 02 / DE (https://github.com/MultiMote/niimbluelib/blob/main/src/packets/commands.ts and enumerations.ts)
- connection response timeout (ms) — 2000 (estimated)
- retry without prefix — True (estimated)
- discovery limit (s) — 18 (estimated)
- handshake limit (s) — 12 (estimated)

Приоритет у знакомой характеристики с двусторонним обменом. Если каналы разделены, драйвер выбирает запись и уведомления внутри одного сервиса. В качестве резервного варианта поддерживается запись с подтверждением. Вариант для распознанных моделей с неизвестным частным сервисом описан на [странице о подключении](https://printers.niim.blue/interfacing/connecting/).

Если нет ответа C2, проверка выполняется по порядку из списка выше с повтором C1 без префикса перед запросом модели. Это собственный порядок восстановления связи. Требуется полный пакет с корректной контрольной суммой и ожидаемым ответом. Явный отказ C2 00 завершает попытку. Резервные запросы не повторяют команды печати. Испытания с имитацией ответов не подтверждают совместимость конкретной модели.

## Проводное соединение

В libjcPrinterSdk.dylib по адресу 0x161410 обнаружен перебор последовательных портов. Вызовы чтения и записи находятся в 0x1c8420 и 0x1c8730. В 0x1c8ac0 аргументы настройки подтверждены инструкциями 0x1c8b64–0x1c8b7c. В нашем приложении порт выбирает человек. В списке видны только последовательные порты с родительским устройством USB в IOKit. Для проводного режима используется тот же обработчик кадров с накоплением фрагментов и проверкой контрольной суммы.

- USB / speed — 230400 baud (0x1c8ac0 and 0x15db88)
- USB / data bits — 8  (0x1c8ac0)
- USB / parity — none  (0x1c8ac0)
- USB / stop bits — 1  (0x1c8ac0)
- USB / flow control — none  (0x1c8ac0)
- USB / connect — 03 + C1 01 01  (0x15e1bc)
- USB / port refresh — 1 s (estimated)

Распайка кабеля и поддержка последовательного USB конкретным принтером не установлены. Проверено на виртуальной паре терминалов macOS.
