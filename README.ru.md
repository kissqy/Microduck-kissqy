<p align="center"><img src="docs/newyear-2027-ru.svg" width="100%" alt="Друзья Microduck! · С Новым 2027 годом! · Пусть сбудутся все желания!" /></p>

<!-- duck-king-video:start -->
<p align="center">
  <a href="https://www.bilibili.com/video/BV1kuyjzjEC1/"><img src="docs/assets/video-getting-started.ru.svg" width="49%" alt="Знакомство с проектом · Смотреть (Bilibili)" /></a>
  <a href="https://www.bilibili.com/video/BV1TY2wzHEgy/"><img src="docs/assets/video-assembly-calibration.ru.svg" width="49%" alt="Сборка и калибровка по шагам · Смотреть (Bilibili)" /></a>
</p>
<!-- duck-king-video:end -->

[简体中文](README.md) | [English](README.en.md) | **Русский** · [Репозиторий на Gitee](https://gitee.com/kissqy/microduck-kissqy)

<div align="center">

# 🦆 Microduck на сервоприводах Feetech HD1910

**Соберите шагающего робота-утку и попробуйте готовые движения. Затем пообщайтесь с голосовым ИИ на китайском языке или обучите утку новым трюкам.**

Radxa ZERO 3W · 15 сервоприводов Feetech HD1910 · Платы HAT, IMU и HUB

**[▶️ Как утка самостоятельно исследует пространство · Bilibili](https://www.bilibili.com/video/BV1h1k9z8E1G/)** · **[Лицевая плата M4 и подсветка](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=ru)**

</div>

**Microduck-kissqy** — авторская версия двуногого робота-утки на сервоприводах Feetech HD1910. Автор проекта kissqy взял за основу [Microduck от Pollen Robotics](https://github.com/pollen-robotics/microduck) версии **0.15.1**.

- **Для сборки и запуска** в репозитории есть образ системы, консоль управления на китайском языке, готовые модели движений в формате ONNX, проекты плат HAT и HUB, проект отдельного модуля IMU для корпуса, а также полный комплект файлов STL и 3MF для печати деталей под HD1910.
- **Для общения с роботом и экспериментов** предусмотрены голосовой ИИ на китайском языке, распознавание изображений с камеры и запуск движений по команде. Для обучения с подкреплением есть отдельное приложение Training Studio.

[Видео и фото](#видео-и-фотографии-робота) · [Особенности проекта](#почему-стоит-выбрать-microduck-kissqy) · [Сборка](#как-собрать-робота) · [Загрузки](#загрузки-и-версии) · [Электроника и печать](#электроника-и-3d-печать) · [Плата M4](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=ru) · [Управление и ИИ](#консоль-управления-и-ии) · [Обучение](#обучение-новым-движениям) · [Лицензии](#условия-использования-и-лицензии)


---

<a id="build-your-duck"></a>

## Как собрать робота

**Для первого запуска не нужно обучать модели самостоятельно.** Соберите робота, запишите образ системы и выполните калибровку. После этого можно пробовать готовые движения из соответствующего выпуска.

<table width="100%">
  <tr>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/shopping.html?lang=ru"><b>① Что купить и сколько это стоит</b></a><br><br>В списке покупок указаны ориентировочные цены на сервоприводы, одноплатный компьютер, платы и остальные детали.<br><sub>Комплектующие и бюджет</sub></td>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/assembly.html?lang=ru"><b>② Как собрать утку</b></a><br><br>Сверяйтесь с 3D-моделью в разобранном виде и фотографиями. Проверьте ориентацию сервоприводов и подключите кабели.<br><sub>Сборка и подключение</sub></td>
  </tr>
  <tr>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru"><b>③ Как сделать первые шаги</b></a><br><br>Запишите образ на карту, настройте Wi-Fi, откалибруйте робота и запустите готовую модель ходьбы.<br><sub>Настройка и первый запуск</sub></td>
    <td width="400" valign="top"><a href="https://kissqy.github.io/Microduck-kissqy/build/advanced.html?lang=ru"><b>④ Как освоить новые движения</b></a><br><br>Этот этап пригодится, если вы хотите обучить робота новому движению или разобраться в обучении с подкреплением.<br><sub>Необязательный этап</sub></td>
  </tr>
</table>

Если вы уже прошли часть этапов, продолжайте с нужного шага. **Для обычной сборки хватит первых трёх этапов. Четвёртый можно пропустить.**

[Главная страница сайта](https://kissqy.github.io/Microduck-kissqy/?lang=ru) · [Покупки](https://kissqy.github.io/Microduck-kissqy/build/shopping.html?lang=ru) · [3D-модель в разобранном виде](https://kissqy.github.io/Microduck-kissqy/build/model.html?lang=ru) · [Подключение и проверка](https://kissqy.github.io/Microduck-kissqy/build/wiring.html?lang=ru) · [Сборка по фото](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?lang=ru) · [Первый запуск](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru) · [Обучение](https://kissqy.github.io/Microduck-kissqy/build/advanced.html?lang=ru)

**На русском языке** · [Краткий обзор](https://kissqy.github.io/Microduck-kissqy/guides/ru.html) · [С чего начать](START-HERE.ru.md) · [Список покупок](DUCK-SHOPPING-LIST.ru.md) · [Руководство по сборке](docs/MICRODUCK-BUILD-GUIDE.ru.md) · [Все руководства](docs/README.ru.md)

---

### Управление с телефона и голосовой ИИ на прогулке

Подключите телефон и робота к одной сети Wi-Fi или включите на телефоне точку доступа и подключите к ней робота. Откройте панель в браузере. Отдельное приложение не требуется, компьютер можно выключить. На улице включите мобильный интернет.

- **Управление.** Задавайте направление ходьбы, поворачивайте голову, выбирайте выражение лица, смотрите видео с камеры и следите за состоянием системы.
- **ИИ на прогулке.** Общайтесь голосом и просите распознать предметы на фото. На телефоне и компьютере доступны одни и те же настройки, ключ API и история диалогов.
- **Поиск IP-адреса.** В списке устройств Bluetooth найдите имя `kissqy <текущий IP>`. Введите указанный адрес в браузере. Сопряжение по Bluetooth не требуется.

Если на карте уже установлен R3, обновите систему через раздел **系统维护** («Обслуживание системы») на компьютере. На новую карту сначала запишите [образ R4](#загрузки-и-версии).

[Скачать консоль V490 (ZIP)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [Baidu · код emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) · [Настройка телефона](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru#mobile) · [Подключение ИИ](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru#ai-activation) · [Исходный код V340](versions/v340/console/)

<table>
<tr>
<td width="50%" align="center" valign="middle">
<a href="https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru#mobile"><img src="docs/assets/tutorials/mobile-console-v484-newyear.webp" width="280" alt="Панель управления kissqyduck на телефоне с видео с камеры, джойстиком и вкладками движений, ИИ и состояния системы" /></a><br>
<sub>Снимок экрана телефона</sub>
</td>
<td width="50%" align="center" valign="middle">
<b>💬 Сообщество в WeChat</b><br><br>
<a href="docs/assets/community-wechat-qr-source-group5-20270102.webp"><img src="docs/assets/community-wechat-qr-source-group5-20270102.webp" width="280" alt="QR-код пятой группы Microduck в WeChat" /></a><br>
<sub>Обсуждаем сборку, калибровку и разработку.<br>QR-код группы № 5 действителен до 9 января 2027 года.<br>Нажмите, чтобы открыть в полном размере.</sub>
</td>
</tr>
</table>

### 🖨️ Полный комплект для печати FrankenDuck

**Обновление от 25 декабря.** Изменены раскладка и настройки нарезки отдельных деталей. Новая форма углублений под головки винтов в ногах с алюминиевыми вставками (стол № 11) снижает риск появления трещин. Роликовые рамы (стол № 4) теперь проще менять, оставляя на месте приводы голеностопов и верхние крепления.

В комплекте Feetech HD1910 есть 45 файлов STL и проект Bambu Studio на 11 столов. Для панели M4 с подсветкой выберите стол № 2, **для IMX219 без светодиодов — стол № 3**. На панели со стола № 3 сохранены фаска окна ToF под 45°, отверстия M2 и новые крепления глаз. Для квадратной кнопки выберите стол № 7, для круглой — № 10.

<p><a href="docs/assets/frankenduck-print/project-02.png"><img src="docs/assets/frankenduck-print/layout-02.webp" width="30%" alt="Стол № 2. Лицевая панель с подсветкой и держатель линзы"></a> <a href="docs/assets/frankenduck-print/project-08.png"><img src="docs/assets/frankenduck-print/layout-08.webp" width="30%" alt="Стол № 8. Верхняя крышка головы, корпус и держатель аккумулятора"></a> <a href="docs/assets/frankenduck-print/project-09.png"><img src="docs/assets/frankenduck-print/layout-09.webp" width="30%" alt="Стол № 9. Подошвы из TPU 90A и ролики"></a></p>

Слева направо показаны лицевая панель с подсветкой и держатель линзы (стол № 2), крышка головы и корпус (№ 8), подошвы из TPU 90A и ролики (№ 9).

[Скачать полный архив RAR](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/%E5%85%A8%E6%96%B0%E4%BC%98%E5%8C%96%E7%BC%9D%E5%90%88%E6%80%AA%E9%B8%AD%E9%B8%AD3D%E6%89%93%E5%8D%B012%E6%9C%8825%E6%97%A5.rar) · [Профиль печати на MakerWorld](https://makerworld.com.cn/zh/models/3258815-microduck-kissqykai-yuan-quan-xin-you-hua-feng-he#profileId-4072396) · [Что изменилось, как выбрать стол и проверить раскладку](hardware/3d-print-frankenduck/README.ru.md)

**[Скачать все 45 файлов STEP](https://codeload.github.com/kissqy/Microduck-kissqy/zip/f62b2f1306b1d4ed7c90fd606528a099fb0cb23a)** · [Детали по группам и советы по редактированию](hardware/3d-print-frankenduck/STP/README.ru.md)

<a id="real-robot-videos-and-photos"></a>

## Видео и фотографии робота

### 🎬 Робот в действии

<!-- Nonbreaking spacer keeps GitHub video columns at a consistent minimum width. -->
<table>
<tr>
  <td width="360" valign="top"><video aria-label="Ночная съёмка" src="https://github.com/user-attachments/assets/22519c77-dc5f-4ab3-bbae-3b1729e20ca8" controls></video><br>Ночная съёмка<span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Microduck поёт, подсветка мигает в такт" src="https://github.com/user-attachments/assets/57a6f1cd-e506-4ce4-975e-0da16fe4e20b" controls></video><br>Microduck поёт, подсветка мигает в такт<span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Microduck на роликах" src="https://github.com/user-attachments/assets/e632c6ce-6776-480d-af0c-d7d860c76e9b" controls></video><br>Microduck на роликах<span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Самостоятельное исследование пространства" src="https://github.com/user-attachments/assets/faea869c-b8e3-4fc9-ad3b-96ac602b4937" controls></video><br>Самостоятельное исследование пространства<span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Подсветка лицевой панели M4" src="https://github.com/user-attachments/assets/28848904-d696-4fec-bedf-225c60e9df86" controls></video><br>Подсветка лицевой панели M4<span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Кнопка питания с фиксацией" src="https://github.com/user-attachments/assets/c7b7b08a-c9b6-4a0a-bc03-21e8a450b3a7" controls></video><br>Кнопка питания с фиксацией<span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Слежение за лазерной точкой" src="https://github.com/user-attachments/assets/7d3de91b-db72-484d-b417-99568fbe9a33" controls></video><br>Слежение за лазерной точкой<span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Бег" src="https://github.com/user-attachments/assets/8abb521b-f9b8-4ba3-8710-97dcf2b73a70" controls></video><br>Бег<span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 1" src="https://github.com/user-attachments/assets/02fb6868-f065-410f-9eaa-304ac3960e17" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 2" src="https://github.com/user-attachments/assets/3cee1526-86f9-4763-92ae-706c8816d8e4" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 3" src="https://github.com/user-attachments/assets/bc18f817-871f-45aa-9c91-64fe6f04ee5f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 4" src="https://github.com/user-attachments/assets/2d98e2c5-3135-4316-ab43-ffc6b0b2101f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 5" src="https://github.com/user-attachments/assets/fc265461-3bab-4ecd-8a82-e4981d8194c4" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 6" src="https://github.com/user-attachments/assets/5cc34fe4-1858-485c-ae48-40f5e1c6180d" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 7" src="https://github.com/user-attachments/assets/3f519ac0-e443-4638-9ad6-9476ee76a386" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 8" src="https://github.com/user-attachments/assets/008bb58b-7bbd-4de7-9687-9b6ef2d42ed7" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 9" src="https://github.com/user-attachments/assets/0a3edb38-0c25-429a-b552-94ea04881bf3" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 10" src="https://github.com/user-attachments/assets/0ec5b46b-1ec0-483a-a95d-3b3f307e155f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 11" src="https://github.com/user-attachments/assets/d09a6bfe-7a28-4266-ba90-de2b331472ad" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 12" src="https://github.com/user-attachments/assets/a604c0e0-af01-413f-ab00-99ccd26db8d5" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 13" src="https://github.com/user-attachments/assets/4508d91c-e91c-40f4-8c3e-5ca5a3f959c3" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 14" src="https://github.com/user-attachments/assets/fd0dfafd-dd02-4852-940c-33706c287e9d" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
  <td width="360" valign="top"><video aria-label="Робот в действии, видео 15" src="https://github.com/user-attachments/assets/693a3272-d814-42f6-86b3-be5cb3b35b0f" controls></video><span aria-hidden="true">&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;</span></td>
</tr>
</table>

[🎬 Все видео с роботом на сайте →](https://kissqy.github.io/Microduck-kissqy/?v=20261119-gallery&lang=ru#more-videos) · [Канал на Douyin →](https://www.douyin.com/user/MS4wLjABAAAAreAIt9HOU709zTxGNJO0eClwbaTKpDbItTruNTEnfiGiXNJjB2y7YdNndIN6mlk-)

<p><b>📷 Фотографии Microduck</b> · <a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-gallery">Открыть галерею из 11 снимков →</a></p>

<table>
<tr>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-10"><img width="70" alt="Microduck стоит на игровом коврике, широко расставив ноги в оранжевых роликах." src="docs/assets/showcase/roller-standing-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-11"><img width="70" alt="Microduck сидит на игровом коврике, оба белых передних колеса направлены к камере." src="docs/assets/showcase/roller-seated-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-08"><img width="70" alt="Microduck сидит на столе с включённой синей подсветкой и светодиодами состояния" src="docs/assets/showcase/night-seated-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-09"><img width="70" alt="Microduck стоит на столе и освещает пространство перед собой синим светом" src="docs/assets/showcase/night-standing-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-04"><img width="70" alt="Microduck на улице, снимок № 4" src="docs/assets/showcase/outdoor-04-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-07"><img width="70" alt="Microduck на улице, снимок № 7" src="docs/assets/showcase/outdoor-07-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-03"><img width="70" alt="Microduck на улице, снимок № 3" src="docs/assets/showcase/outdoor-03-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-05"><img width="70" alt="Microduck на улице, снимок № 5" src="docs/assets/showcase/outdoor-05-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-02"><img width="70" alt="Microduck на улице, снимок № 2" src="docs/assets/showcase/outdoor-02-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-06"><img width="70" alt="Microduck на улице, снимок № 6" src="docs/assets/showcase/outdoor-06-thumb.webp" /></a></td>
<td><a href="https://kissqy.github.io/Microduck-kissqy/?v=20261225-roller-gallery&amp;lang=ru#photo-01"><img width="70" alt="Microduck на улице, снимок № 1" src="docs/assets/showcase/outdoor-01-thumb.webp" /></a></td>
</tr>
</table>

<sub>В этих роликах показан настоящий робот. Демоверсии консолей ниже работают на смоделированных данных. Они не подключаются к роботу и не запускают обучение.</sub>


---

<!-- replica-choice:start -->
<a id="why-choose-microduck-kissqy"></a>

## Почему стоит выбрать Microduck-kissqy

**В одном месте собраны материалы для всех этапов, от первой сборки до обучения новым движениям.**

В проект входят программы, электроника, готовые модели движений, **файлы для печати деталей под Feetech HD1910**, инструкции и отдельное приложение Training Studio. Сначала купите комплектующие, напечатайте детали и соберите робота. Затем запишите образ системы, настройте сеть и выполните калибровку. Дальше можно управлять уткой, общаться с ней на китайском языке и обучать её новым движениям.

<table width="100%">
  <tr>
    <td width="400" valign="top"><b>🦆 Готовые движения</b><br><br>Утка умеет ходить, садиться и вставать, наклоняться за предметом, кувыркаться вперёд и бить по мячу правой или левой ногой. Есть и модели для симметричного скольжения на роликах, приседания, разворота на месте и подъёма после падения.<br><br><sub>После сборки, записи образа и калибровки используйте модели из подходящего выпуска.</sub></td>
    <td width="400" valign="top"><b>🎮 Консоль управления и голосовой ИИ</b><br><br>В графическом интерфейсе на китайском языке можно подключить робота, откалибровать сервоприводы и IMU, увидеть позу в 3D и показания суставов, работать с камерой и геймпадом, обновлять прошивку. В V340 с телефона и компьютера доступна одна и та же служба ИИ на роботе. Она поддерживает диалог на китайском языке, распознавание фотографий, выбор голоса и персонажа и запуск движений.<br><br><sub>Для ИИ нужны данные доступа к сервису и подключение к сети.</sub></td>
  </tr>
  <tr>
    <td width="400" valign="top"><b>🔧 Совместимые платы и программы</b><br><br>Для одной конфигурации подготовлены проекты HAT, IMU и HUB, спецификации компонентов, файлы для печати, схемы подключения, образ системы и прошивка. Платы можно изготовить самостоятельно или приобрести в сборе.<br><br><sub>Базовая конфигурация — ZERO 3W и 15 сервоприводов HD1910. Для сторонних плат и изменений механики проверяйте совместимость отдельно.</sub></td>
    <td width="400" valign="top"><b>🧠 Модели автора и инструменты обучения</b><br><br>Для моделей указаны источники, а в роликах показана работа на реальном роботе. Training Studio позволяет выбирать задачу и параметры обучения, управлять очередью, следить за графиками вознаграждения, оценивать результат в симуляторе и экспортировать модели в ONNX.<br><br><sub>Начните с готовых моделей, а к новым движениям переходите, когда робот уже работает.</sub></td>
  </tr>
</table>

**Этот проект — один из основных источников моделей движений для HD1910 в сообществе Microduck.**

В описании моделей системного образа fanhao **автором 10 моделей указан kissqy**. Там же отмечено, что исходные веса сохранены. [Посмотреть сведения об авторстве](https://github.com/fanhao375/microduck-replica/blob/master/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt).

**[Сравнить возможности Microduck-kissqy и других проектов →](https://kissqy.github.io/Microduck-kissqy/?lang=ru#why-us)**

<sub>В сравнении учтены только версии, доступные публично на <b>18 ноября 2026 года</b>.<br>[Подробное сравнение со ссылками на источники](docs/MICRODUCK-COMPARISON.ru.md) · Официальный Microduck, Luwu XGO-Duck, AI-FanGe, fanhao375, OpenMicroDuck и Microduck-kissqy.</sub>
<!-- replica-choice:end -->


---

<a id="downloads-and-versions"></a>

## Загрузки и версии


**Используйте консоль управления V490 и образ R4. Если на карте уже установлен R3, обновите его без перезаписи карты.**

| Задача | Куда перейти |
| --- | --- |
| Скачать консоль управления | [Скачать консоль V490 (ZIP)](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-Console-Studio-V490.zip) · [Baidu · код emqb](https://pan.baidu.com/s/14MrGBpPhoh_TNobGS9bTGQ?pwd=emqb) |
| Подготовить новую карту microSD (TF) | [Скачать образ R4](https://github.com/kissqy/Microduck-kissqy/releases/download/console-studio-v490/kissqyduck-zero4w-R4.img.xz) · [Baidu · код k9wc](https://pan.baidu.com/s/1QfAkOznJJiBTF9Yud40Fdw?pwd=k9wc) · [Инструкция по записи](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru#flash) |
| Обновить существующую карту с R3 | [Обновление программы и прошивки](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru#firmware) |
| Обучить робота новым движениям | [Этап 4. Обучение, демоверсия и исходный код](https://kissqy.github.io/Microduck-kissqy/build/advanced.html?lang=ru) |

> [!NOTE]
> **Модели движений, обученные kissqy**
>
> Используйте модели в личных некоммерческих проектах. При распространении укажите автора kissqy, сохраните ссылку на репозиторий и условия лицензии. Не выдавайте переименованные или переупакованные модели за результат собственного обучения.
>
> **Мы сохранили цифровые отпечатки весов, чтобы можно было проверить происхождение моделей, обученных kissqy.** [Условия использования на английском языке](microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.en.md)

**[Описание выпуска V490](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v490) · 1 января 2027 г. · приложение ZERO V198 · ядро управления движением V157**

Если у вас уже есть карта с R3, обновите систему на ней. На новую карту сначала запишите R4. Полностью распакуйте V490 в новую папку и запустите программу из неё. Размер полного ZIP-архива превышает лимит импорта в V360.

[Технические руководства](https://kissqy.github.io/Microduck-kissqy/topics/?lang=ru) · [Видео и фотографии робота](https://kissqy.github.io/Microduck-kissqy/gallery/?lang=ru)

<a id="hardware-and-printing"></a>

## Электроника и 3D-печать

### 🔧 Платы робота

Автор разработал платы HAT, IMU и HUB и проверил их на роботе. Поверхностный монтаж компонентов (SMT) выполняет **JLCPCB**. В руководстве по электронике собраны схемы, спецификации компонентов и описание изготовления всех трёх плат.

<table width="100%">
  <tr>
    <td width="25%" align="center" valign="top"><strong>HAT</strong><br /><a href="docs/assets/boards/hat-white.webp"><img src="docs/assets/boards/hat-white.webp" width="200" alt="Обе стороны платы HAT" /></a></td>
    <td width="25%" align="center" valign="top"><strong>HUB</strong><br /><a href="docs/assets/boards/hub-white.webp"><img src="docs/assets/boards/hub-white.webp" width="200" alt="Распределительная плата HUB V3 в трёх ракурсах" /></a></td>
    <td width="25%" align="center" valign="top"><strong>IMU</strong><br /><a href="docs/assets/boards/imu-white.webp"><img src="docs/assets/boards/imu-white.webp" width="200" alt="Плата IMU для корпуса" /></a></td>
    <td width="25%" align="center" valign="top"><strong>Плата питания</strong><br /><a href="hardware/BANANA-POWER.en.md"><img src="docs/assets/boards/banana-white.png" width="200" alt="Плата питания с двумя штыревыми контактами для аккумулятора и угловым разъёмом" /></a></td>
  </tr>
  <tr>
    <td width="25%" align="center" valign="top"><strong>Плата шеи</strong><br /><a href="docs/assets/boards/neck-integrated-white-20261207.jpg"><img src="docs/assets/boards/neck-integrated-white-20261207.jpg" width="200" alt="Плата шеи и её расположение на сервоприводах" /></a></td>
    <td width="25%" align="center" valign="top"><strong>Плата с кнопкой</strong><br /><a href="docs/assets/boards/banana-switch-white.webp"><img src="docs/assets/boards/banana-switch-white.webp" width="200" alt="Кнопка с фиксацией, разъём и два контакта на плате питания" /></a></td>
    <td width="25%" align="center" valign="top"><strong>Лицевая плата M4</strong><br /><a href="docs/assets/boards/face-m4-both-white.webp"><img src="docs/assets/boards/face-m4-both-white.webp" width="200" alt="Обе стороны лицевой платы M4 с подсветкой" /></a></td>
    <td width="25%" align="center" valign="top"><strong>Датчик ToF R2</strong><br /><a href="docs/assets/boards/tof-r2-both-white.webp"><img src="docs/assets/boards/tof-r2-both-white.webp" width="200" alt="Отдельная плата ToF R2 с датчиком спереди и четырёхконтактным разъёмом сзади" /></a></td>
  </tr>
</table>

| Плата | Назначение и подключение |
| --- | --- |
| **HAT** | Соединяет ZERO 3W с шиной сервоприводов. На плате расположены разъёмы питания, связи и аудио. [Разъёмы и распиновка](https://kissqy.github.io/Microduck-kissqy/build/wiring.html?lang=ru#hat-wiring) |
| **Распределительная плата HUB V3** | Распределяет питание от аккумулятора и разводит шину сервоприводов через разъёмы AMP2.0. Конденсатор на 1000 мкФ сглаживает скачки напряжения при запуске сервоприводов. |
| **IMU корпуса** | Измеряет ориентацию корпуса. На готовой плате уже установлена прошивка FT6. Если закрепить плату на напечатанном по проекту аккумуляторном отсеке, можно использовать калибровку автора. |
| **Плата питания с контактами «банан»** | Два штыревых контакта подают питание от аккумулятора NP-F550. Комплектный кабель с разъёмом AMP2.0 подключается к HUB V3 без пайки. [Фото и подключение](hardware/BANANA-POWER.ru.md) · [Схема и печатная плата](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/ProPrj_microduck_bnana_pcb_2026-12-10.epro2) |
| **Соединительная плата шеи** | Крепится сзади к двум сервоприводам шеи. Провода выходят сбоку, чтобы их не зажимало при поворотах и наклонах головы. За основу взята [соединительная плата lxm](https://github.com/lxm/microduck-maker/tree/main/tools/neck-interconnect). [Фотографии установки](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?lang=ru#neck-board) · [Проект R6](hardware/ProPrj_KISSQY_NECK_R6_2026-12-08.epro2) |
| **Плата питания с фиксируемой кнопкой** | Два штыревых контакта соединяют плату с NP-F550. Чтобы включить робота, нажмите кнопку один раз. Повторное нажатие отключает питание. Аккумулятор остаётся в отсеке. [Посмотреть демонстрацию](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=ru#banana-switch-demo). |
| **Лицевая плата M4 с подсветкой** | Подсветка поддерживает семь цветов и регулировку яркости. Индикаторы показывают заряд, подключение к сети, состояние контроллера и передачу видео. Датчик ToF спереди измеряет расстояние до препятствий, а IMU сзади отслеживает движения головы. Для подключения к HAT достаточно одного четырёхжильного кабеля. [Описание платы и фотографии установки](https://kissqy.github.io/Microduck-kissqy/build/face.html?lang=ru#board) |
| **Отдельный модуль ToF R2** | Добавляет стандартной лицевой панели **измерение расстояния по сетке 8×8**. Датчик VL53L5CX измеряет расстояния в 64 зонах, чтобы робот мог определить направление и расстояние до препятствия. Кабель с четырьмя жилами подключается к разъёму J5 на HAT. **Пайка не требуется.** |

**С готовыми платами и комплектными кабелями робот собирается без пайки.** Для этого используйте совместимые HAT, IMU, HUB V3 и плату питания с контактами «банан» из этого проекта.

[Проекты плат и изготовление](hardware/README.ru.md) · [Полный проект HUB V3](hardware/ProPrj_DXL_HUB_V3_2026-11-14.epro2) · [Прошивка и программирование самодельной IMU](hardware/IMU-FIRMWARE.ru.md) · [Видео о сборке IMU](https://www.bilibili.com/video/BV1qapz6PERs/)

---

<a id="chinese-robot-console-and-ai"></a>

## Консоль управления и ИИ

В консоли управления можно подключиться к роботу, откалибровать его, просмотреть показания датчиков, выбрать движения и обновить прошивку. Интерфейс программы сейчас на китайском языке. В инструкциях приведены названия кнопок и порядок действий.

| Раздел | Возможности |
| --- | --- |
| **Подключение и калибровка** | Запись образа для ZERO 3W, настройка Wi-Fi через точку доступа, поиск IP-адреса, проверка нулевого положения и направления сервоприводов, калибровка суставов и IMU. |
| **Движение и обратная связь** | 3D-модель позы в реальном времени, показания суставов и IMU, управление с геймпада или через браузер. |
| **Камера и компьютерное зрение** | Камера IMX219, видеопоток WebRTC в локальной сети и распознавание изображений по запросу. |
| **Голосовой ИИ на китайском языке** | Голосовое общение через сервис Doubao, настройка голоса и персонажа, запуск готовых движений. |
| **Обслуживание системы** | Обновление совместимой прошивки, настройка Wi-Fi и просмотр состояния устройства. |

**Для калибровки и обновлений используйте консоль на компьютере.** После обновления подключите телефон к той же сети, что и утка. В браузере телефона откройте `http://<duck-IP>:8091`, подставив вместо `<duck-IP>` IP-адрес робота. Теперь можно управлять им, смотреть видео и общаться с ИИ без компьютера. [Подключение, настройка сети, калибровка и управление](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru#downloads) · [Сопряжение геймпада и назначение кнопок (V365, на китайском)](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru#gamepad-pairing)

[Руководство по управлению](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru) · [Описание V340 и подключение телефона в картинках](https://github.com/kissqy/Microduck-kissqy/releases/tag/console-studio-v340) · [Описание последнего выпуска](https://github.com/kissqy/Microduck-kissqy/releases/latest)

<sub>В демоверсии Training Studio используются смоделированные данные. Для голосового ИИ укажите ключ облачного сервиса и убедитесь, что плата ZERO может подключиться к нему. Автономный запуск языковой модели на самой плате не предусмотрен.</sub>


---

<a id="train-your-own-movements"></a>

## Обучение новым движениям

**В отдельном приложении Training Studio можно освоить обучение с подкреплением и научить робота новым движениям.** Для обычной сборки и повседневного управления достаточно готовых моделей.

Выберите задачу и набор параметров обучения. Следите за очередью и графиками вознаграждения, оценивайте контрольные точки в симуляторе, а затем экспортируйте модель в ONNX и проверьте на роботе. Сначала убедитесь, что базовая конфигурация работает. Затем проверяйте по одному изменению за раз.

[Обзор Training Studio R1.5.27](microduck-hd1910/training-console/README.en.md) · [Руководство пользователя](microduck-hd1910/training-console/USER-GUIDE.en.md) · [Онлайн-демонстрация](https://kissqy.github.io/Microduck-kissqy/build/advanced.html?lang=ru#training-console) · [Скачать Training Studio](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/versions/v167/release-assets/Microduck-Training-Studio-R1.5.27.zip)

<sub>Наличие задачи и набора параметров ещё не означает, что модель движения прошла полный цикл обучения и проверку на роботе. Сведения о весах, источниках и демонстрациях приведены в [перечне моделей](microduck-hd1910/docs/MODEL-PROVENANCE.en.md).</sub>


---

<a id="usage-and-licensing"></a>

## Условия использования и лицензии

**Совместимость с оборудованием, которое отличается от описанного в репозитории, не гарантируется.** Ориентируйтесь на опубликованные здесь версии HAT, IMU и HUB. Если вы меняете платы, сервоприводы или механику, проверяйте совместимость отдельно.

Автор не предоставлял разрешение на использование проекта ни одной коммерческой организации. Для коммерческого использования сначала [свяжитесь с автором](docs/assets/purchase-wechat-qr.jpg) и соблюдайте [лицензии отдельных компонентов](LICENSE).

- **Авторское ПО и обученные модели.** Оригинальные консоли управления, инструменты, документация и веса моделей для HD1910, на которые прямо распространяются условия личного некоммерческого использования, предназначены для личного обучения, исследований и некоммерческого применения. Для коммерческого использования или использования организациями необходимо письменное разрешение.
- **Авторские проекты плат.** Воспроизводить оригинальные разработки и инженерные материалы, права на которые принадлежат автору, разрешено только для личных некоммерческих целей. Для коммерческого производства, продажи или интеграции требуется предварительное письменное разрешение. См. [лицензию на проекты плат](hardware/LICENSE).
- **Материалы исходного проекта и сторонних разработчиков.** Для остальных компонентов, в том числе для кода адаптации, который автор уже опубликовал под лицензией Apache, действуют их собственные лицензии. Это описание не меняет их условий.

[Права на ПО и модели](microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.en.md) · [Происхождение моделей](microduck-hd1910/docs/MODEL-PROVENANCE.md) · [Условия личного некоммерческого использования](microduck-hd1910/LICENSES/Personal-NonCommercial.txt) · [Уведомления о сторонних компонентах](microduck-hd1910/docs/THIRD-PARTY.en.md)

### Заметки автора и сообщество

Это мой личный проект по сборке и доработке официального Microduck. При программировании я в том числе пользовался помощью ИИ. Надеюсь, эти материалы помогут вам избежать лишних трудностей и поставить свою утку на ноги. Буду рад звезде на GitHub, вопросам и отзывам. [Мой дневник разработки](docs/AUTHOR-JOURNEY.ru.md)

[Частые вопросы](docs/MICRODUCK-FAQ.ru.md) · [Архив обсуждений и запросов на слияние](docs/GitHub-Issues-PR-Archive-20261116.md)

<a id="feetech-certificate"></a>
<table align="center">
  <thead>
    <tr>
      <th align="center" width="33%">❤️ Поддержать автора</th>
      <th align="center" width="33%">💬 Связаться с автором</th>
      <th align="center" width="33%">📜 Сотрудничество с Feetech</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td align="center" valign="middle"><a href="https://github.com/user-attachments/assets/49054608-65ba-41d6-b3f1-a97941976c4b"><img src="https://github.com/user-attachments/assets/49054608-65ba-41d6-b3f1-a97941976c4b" width="180" alt="QR-код для поддержки автора" /></a></td>
      <td align="center" valign="middle"><a href="docs/assets/purchase-wechat-qr.jpg"><img src="docs/assets/purchase-wechat-qr.jpg" width="166" alt="QR-код автора в WeChat" /></a></td>
      <td align="center" valign="middle"><a href="docs/assets/feetech-kissqy-certificate.webp"><img src="docs/assets/feetech-kissqy-certificate.webp" width="169" alt="Документ Feetech о сотрудничестве с автором проекта Microduck-kissqy в качестве приглашённого блогера" /></a></td>
    </tr>
  </tbody>
</table>
<p align="center"><sub>Нажмите на изображение, чтобы открыть его в полном размере</sub></p>
