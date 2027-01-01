[简体中文](MICRODUCK-COMPARISON.md) | [English](MICRODUCK-COMPARISON.en.md) | **Русский** · [Веб-версия](https://kissqy.github.io/Microduck-kissqy/?lang=ru#why-us)

# Почему стоит выбрать Microduck-kissqy и чем отличаются другие проекты

**Всё для сборки робота-утёнка, от первых шагов до обучения новым движениям.**

Сравнение рассчитано на тех, кто собирает робота для себя на базе ZERO 3W и сервоприводов Feetech HD1910 и готов пользоваться китайским интерфейсом.

> **Материалы сторонних проектов проверены 18 ноября 2026 года.** 2 декабря 2026 года мы обновили ссылку на панель управления в этом репозитории до V340. Сравнение с другими проектами отражает их состояние на дату первоначальной проверки.

## Что предлагает Microduck-kissqy

### 1. Материалы и инструменты для всех этапов сборки

**В одном месте собраны программы, документация на электронику, готовые модели движений, файлы для печати под HD1910, инструкции и отдельная студия обучения.**

Сначала закупите компоненты, распечатайте детали, соберите робота, запишите образ, настройте сеть и выполните калибровку. После этого можно управлять роботом, общаться с ИИ на китайском и обучать утёнка новым движениям. [Все этапы сборки](https://kissqy.github.io/Microduck-kissqy/?lang=ru)

### 2. Готовые движения без самостоятельного обучения

**Робот умеет ходить, садиться и вставать, поднимать предметы, делать кувырок вперёд и бить по мячу обеими ногами. Для варианта на роликах доступны скольжение, приседание, поворот на месте и подъём после падения.**

Проект стал одним из основных источников моделей движений для HD1910 в сообществе. В описании образа другого проекта автором десяти моделей указан kissqy. Состав моделей проверяйте в пакете конкретного выпуска. [Модели и их происхождение](https://github.com/kissqy/Microduck-kissqy/blob/main/microduck-hd1910/docs/MODEL-PROVENANCE.md)

### 3. Панель управления на китайском и инструкции по подключению ИИ

**В графическом интерфейсе можно калибровать сервоприводы и IMU, смотреть позу робота в 3D и показания суставов, работать с камерой и геймпадом и обновлять прошивку.**

В V340 телефон и компьютер используют общую службу ИИ на ZERO. Можно вести диалог, распознавать объекты на снимках, выбирать голос и запускать движения. На телефоне также доступны управление роботом и прямая видеотрансляция. Для облачного ИИ нужны данные доступа к сервису и интернет. [Панель V340 и ИИ](../versions/v340/README.en.md)

### 4. Совместимые платы HAT, IMU и HUB

**В комплект материалов входят проекты плат, перечни компонентов, схемы подключения, системный образ и прошивка. Платы можно изготовить самостоятельно или купить в сборе.**

С панели на компьютере можно присвоить приводам номера и откалибровать среднее положение через HAT без адаптера URT2. [Документация по электронике](https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/README.ru.md)

### 5. Файлы для печати под HD1910 и пошаговые инструкции

**Для сборки с HD1910 доступны файлы STL и 3MF, инструкции по расчёту бюджета, закупке, сборке, подключению, записи образа и калибровке, а также ответы на частые вопросы.**

Единая эталонная конфигурация с ZERO 3W и 15 приводами HD1910 избавляет от необходимости самостоятельно согласовывать разные варианты сборки. [Печать и сборка](https://github.com/kissqy/Microduck-kissqy/blob/main/hardware/3d-print-frankenduck/README.ru.md)

### 6. Отдельная студия обучения новым движениям

**Открытая версия студии поддерживает 14 видов движений и 35 конфигураций заданий. Доступны очередь заданий, подключение к серверу обучения по SSH, графики награды, оценка в симуляции и экспорт в ONNX.**

Сначала запустите робота с готовыми моделями. Результаты длительного обучения и испытаний на роботе проверяйте по записям для каждого движения. [Руководство по студии обучения](https://github.com/kissqy/Microduck-kissqy/blob/main/microduck-hd1910/training-console/README.md)

## Чего не хватало в других репозиториях на дату проверки

### [fanhao375](https://github.com/fanhao375/microduck-replica)

- **Десять моделей движений в образе взяты из проекта kissqy с сохранением исходных весов.**
- Свободное голосовое общение с ИИ не подключено.
- В студии обучения нет настройки среды по SSH, последовательной очереди, интерактивной оценки моделей управления и проверки при каждом экспорте.
- Новым самостоятельно обученным моделям ещё предстоят длительное обучение и приёмочные испытания на роботе. Перечисленные движения на роликах на реальном роботе не проверялись.

Материалы на **18.11.2026** · [Авторство моделей в образе](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/image/overlay/usr/share/doc/microduck/模型说明.txt) · [Описание проекта](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/README.md) · [Сравнение функций обучения](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/training-studio/docs/reference-comparison-2026-10-23.md) · [Студия обучения](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/training-studio/README.md)

### [OpenMicroDuck](https://github.com/JoyandAI/OpenMicroDuck)

- Нет панели для обучения новым движениям. Motion Lab воспроизводит готовые модели и позволяет проверять их в симуляции.
- Не опубликованы полные производственные проекты HAT, подключённого к шине модуля IMU, платы HUB и платы съёма питания.
- Не описано, как объединить свободный диалог с ИИ на китайском, зрительное распознавание и движения.
- В комплекте OpenMD отсутствуют модели удара левой ногой и движений на роликах.
- Полные инструкции на китайском и английском ещё в работе.

Материалы на **18.11.2026** · [Руководство Motion Lab](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/motion-lab/README.md) · [Состояние интеграции плат](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/docs/bom.md) · [Конфигурация моделей OpenMD](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/policies/README.md) · [Ход работ и планы](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/README.md)

### [Pollen Robotics](https://github.com/pollen-robotics/microduck)

- Нет готового комплекта из образа, конфигурации и моделей для HD1910.
- Нет адаптированных под HD1910 деталей для печати.
- Конструкторская и производственная документация на механику и электронику робота опубликована не полностью.
- Нет отдельной графической панели обучения на китайском.
- Нет полного руководства на китайском по сборке с HD1910 с нуля.

Материалы на **18.11.2026** · [Официальная среда выполнения](https://github.com/pollen-robotics/microduck/blob/56424efe58b7de40efcf3b2d3a5cd169ee83a182/README.md) · [Официальный проект обучения с подкреплением](https://github.com/pollen-robotics/microduck_rl/blob/0daab160d3fb1c2cbaba16a4a19052f36709dd9e/README.md) · [Какие материалы по оборудованию опубликованы](https://pollen-robotics.com/microduck/press-kit/)

### [AI-FanGe](https://github.com/AI-FanGe/Microduck-build-tutorial)

- Нет комплекта ПО и адаптированных печатных деталей для связки ZERO 3W и HD1910.
- Нет комплекта проектов плат HAT, IMU и HUB для HD1910.
- Отсутствуют единая графическая панель управления роботом и отдельная студия обучения.
- Голосовое общение с ИИ на китайском, анализ изображений и движения не объединены в единый процесс.
- В комплект входит только `walk.onnx`. Моделей для других движений и езды на роликах нет.

Материалы на **18.11.2026** · [Руководство по оборудованию и запуску](https://github.com/AI-FanGe/Microduck-build-tutorial/blob/49678215d0b40529522772a40c06c216390449dd/README.md) · [Структура проекта](https://github.com/AI-FanGe/Microduck-build-tutorial/tree/49678215d0b40529522772a40c06c216390449dd) · [Исходный код обучения и экспорта](https://github.com/AI-FanGe/Microduck-build-tutorial/tree/49678215d0b40529522772a40c06c216390449dd/mjlab_microduck) · [Каталог моделей в комплекте](https://github.com/AI-FanGe/Microduck-build-tutorial/tree/49678215d0b40529522772a40c06c216390449dd/microduck/src/agents)

### [Luwu XGO-Duck](https://github.com/LuwuDynamics/xgoduck_hardware)

- Нет графической студии обучения с настройкой среды по SSH и очередью заданий.
- Нет готовой конфигурации для ZERO 3W, HAT, IMU и HUB.
- Модели управления, геометрия печатных деталей и среда выполнения рассчитаны на сборку с UNO Q. Их нельзя напрямую переносить между этими вариантами сборки.

Материалы на **18.11.2026** · [Обучение и интерфейс моделей](https://github.com/LuwuDynamics/xgoduck_rl/blob/a4c78aacd5eaa724cf246fe12d24bfe1e837fa50/README.md) · [Оборудование и сборка](https://github.com/LuwuDynamics/xgoduck_hardware/blob/21501676e4413f81480d36b591aedd729412c959/README_CN.md) · [Среда выполнения и установка](https://github.com/LuwuDynamics/xgoduck_runtime_arduino/blob/3f9db11c376030d234c5b1299862211e87b590f1/README_CN.md)

## Происхождение моделей движений

В [описании моделей образа fanhao](https://github.com/fanhao375/microduck-replica/blob/master/software/image/overlay/usr/share/doc/microduck/%E6%A8%A1%E5%9E%8B%E8%AF%B4%E6%98%8E.txt) **автором десяти перечисленных моделей указан kissqy**. Там же отмечено, что веса и метаданные развёртывания сохранены. Это подтверждает вклад проекта в создание именно этих моделей. Распространять вывод на всё содержимое другого репозитория нельзя.

При обучении и адаптации автор опирался на официальные средства обучения, готовые задачи и наработки сообщества. Авторство этих компонентов принадлежит их создателям. [Происхождение каждой модели](https://github.com/kissqy/Microduck-kissqy/blob/main/microduck-hd1910/docs/MODEL-PROVENANCE.md)

## Область применения и границы проверок

- Поддержка распространяется на опубликованные конфигурации HAT, IMU и HUB. Для сторонних плат, других сервоприводов и изменений механики совместимость нужно проверять отдельно. Сначала добейтесь стабильной работы эталонной сборки, затем проверяйте по одному изменению за раз.
- Образ R3 проверили на трёх картах microSD после записи. Во всех трёх случаях при первом включении робот загрузился и создал точку доступа для настройки сети. [Инструкция по записи · R4](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru#flash)
- Демонстрации на роботе, результаты симуляции и веса в комплекте рассматриваются отдельно. Балансирование на одной ноге показано на реальном роботе. На странице происхождения моделей пока нет однозначной связи между этим видео и отдельно опубликованными весами. Видео не гарантирует наличия такой модели в текущем пакете.
- Для обычного использования обучение не требуется. Наличие задания в студии ещё не означает, что модель прошла длительное обучение и испытания на роботе. Результаты проверяйте отдельно для каждого движения.
- Материалы проекта, исходных разработчиков и третьих сторон сохраняют собственные лицензии. Часть авторских материалов разрешена только для личного некоммерческого использования. См. [лицензии компонентов](../LICENSE) и [права на ПО и модели](../microduck-hd1910/docs/SOFTWARE-MODEL-RIGHTS.en.md).
- Эта страница помогает выбрать вариант сборки и сверить опубликованные данные. Она не вводит новую проверенную эталонную конфигурацию (Known-Good) для оборудования, прошивки или моделей управления.

## Начать сборку

[① Список покупок](https://kissqy.github.io/Microduck-kissqy/build/shopping.html?lang=ru) → [② Сборка и подключение](https://kissqy.github.io/Microduck-kissqy/build/assembly.html?lang=ru) → [③ Запись образа и первые шаги](https://kissqy.github.io/Microduck-kissqy/build/start.html?lang=ru)

<details>
<summary>Проверенные версии и источники</summary>

## Проверенные версии и источники

| Репозиторий | Проверенный коммит |
| --- | --- |
| JoyandAI/OpenMicroDuck | [379e19195410](https://github.com/JoyandAI/OpenMicroDuck/tree/379e1919541041f23d816a01c0c9755c7b12a3c9) |
| fanhao375/microduck-replica | [de8b67ddcd24](https://github.com/fanhao375/microduck-replica/tree/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e) |
| pollen-robotics/microduck | [56424efe58b7](https://github.com/pollen-robotics/microduck/tree/56424efe58b7de40efcf3b2d3a5cd169ee83a182) |
| AI-FanGe/Microduck-build-tutorial | [49678215d0b4](https://github.com/AI-FanGe/Microduck-build-tutorial/tree/49678215d0b40529522772a40c06c216390449dd) |
| LuwuDynamics/xgoduck_hardware | [21501676e441](https://github.com/LuwuDynamics/xgoduck_hardware/tree/21501676e4413f81480d36b591aedd729412c959) |
| JoyandAI/microduck | [71c6303be7f7](https://github.com/JoyandAI/microduck/tree/71c6303be7f7e139d9f079cbdc34ef085a372e3f) |
| JoyandAI/microduck_rl | [22916b9d82f2](https://github.com/JoyandAI/microduck_rl/tree/22916b9d82f250caa563ed9a56976eb33243fb91) |
| LuwuDynamics/xgoduck_runtime_arduino | [3f9db11c3760](https://github.com/LuwuDynamics/xgoduck_runtime_arduino/tree/3f9db11c376030d234c5b1299862211e87b590f1) |
| LuwuDynamics/xgoduck_rl | [a4c78aacd5ea](https://github.com/LuwuDynamics/xgoduck_rl/tree/a4c78aacd5eaa724cf246fe12d24bfe1e837fa50) |
| pollen-robotics/microduck_rl | [0daab160d3fb](https://github.com/pollen-robotics/microduck_rl/tree/0daab160d3fb1c2cbaba16a4a19052f36709dd9e) |

- [Описание проекта](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/README.md)
- [Студия обучения](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/training-studio/README.md)
- [Сравнение функций обучения](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/training-studio/docs/reference-comparison-2026-10-23.md)
- [Служба обучения](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/training-studio/training_studio/service.py)
- [Реестр конфигураций заданий](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/training-studio/training_studio/config.py)
- [Проверка обучения](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/training-studio/docs/verification.md)
- [Проверка равновесия](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/training-studio/docs/action-lab-verification.md)
- [Авторство моделей в образе](https://github.com/fanhao375/microduck-replica/blob/de8b67ddcd24e4b01069a174417ce9f8a7ae2c0e/software/image/overlay/usr/share/doc/microduck/模型说明.txt)
- [Ход работ и планы](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/README.md)
- [Руководство Motion Lab](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/motion-lab/README.md)
- [Связанный проект обучения с подкреплением](https://github.com/JoyandAI/microduck_rl/blob/22916b9d82f250caa563ed9a56976eb33243fb91/README.md)
- [Состояние интеграции плат](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/docs/bom.md)
- [Планы по аппаратной части](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/docs/architecture.md)
- [Структура опубликованных файлов](https://github.com/JoyandAI/OpenMicroDuck/tree/379e1919541041f23d816a01c0c9755c7b12a3c9)
- [Конфигурация моделей OpenMD](https://github.com/JoyandAI/OpenMicroDuck/blob/379e1919541041f23d816a01c0c9755c7b12a3c9/policies/README.md)
- [Происхождение весов для среды выполнения](https://github.com/JoyandAI/microduck/blob/71c6303be7f7e139d9f079cbdc34ef085a372e3f/policies/README.md)
- [Интерфейс управления](https://github.com/JoyandAI/microduck/blob/71c6303be7f7e139d9f079cbdc34ef085a372e3f/webd/web/index.html)
- [Официальная среда выполнения](https://github.com/pollen-robotics/microduck/blob/56424efe58b7de40efcf3b2d3a5cd169ee83a182/README.md)
- [Официальный проект обучения с подкреплением](https://github.com/pollen-robotics/microduck_rl/blob/0daab160d3fb1c2cbaba16a4a19052f36709dd9e/README.md)
- [Структура официального репозитория обучения](https://github.com/pollen-robotics/microduck_rl/tree/0daab160d3fb1c2cbaba16a4a19052f36709dd9e)
- [Официальные параметры развёртывания](https://github.com/pollen-robotics/microduck/blob/56424efe58b7de40efcf3b2d3a5cd169ee83a182/deploy/robotd.toml)
- [Какие материалы по оборудованию опубликованы](https://pollen-robotics.com/microduck/press-kit/)
- [Руководство по оборудованию и запуску](https://github.com/AI-FanGe/Microduck-build-tutorial/blob/49678215d0b40529522772a40c06c216390449dd/README.md)
- [Структура проекта](https://github.com/AI-FanGe/Microduck-build-tutorial/tree/49678215d0b40529522772a40c06c216390449dd)
- [Исходный код обучения и экспорта](https://github.com/AI-FanGe/Microduck-build-tutorial/tree/49678215d0b40529522772a40c06c216390449dd/mjlab_microduck)
- [Каталог моделей в комплекте](https://github.com/AI-FanGe/Microduck-build-tutorial/tree/49678215d0b40529522772a40c06c216390449dd/microduck/src/agents)
- [Оборудование и сборка](https://github.com/LuwuDynamics/xgoduck_hardware/blob/21501676e4413f81480d36b591aedd729412c959/README_CN.md)
- [Среда выполнения и установка](https://github.com/LuwuDynamics/xgoduck_runtime_arduino/blob/3f9db11c376030d234c5b1299862211e87b590f1/README_CN.md)
- [Обучение и интерфейс моделей](https://github.com/LuwuDynamics/xgoduck_rl/blob/a4c78aacd5eaa724cf246fe12d24bfe1e837fa50/README.md)
- [Структура репозитория обучения](https://github.com/LuwuDynamics/xgoduck_rl/tree/a4c78aacd5eaa724cf246fe12d24bfe1e837fa50)

</details>
