[简体中文](README.md) | [English](README.en.md) | **Русский**

# Microduck · Детали для 3D-печати в формате STEP

**[Скачать все 45 файлов STEP](https://codeload.github.com/kissqy/Microduck-kissqy/zip/f62b2f1306b1d4ed7c90fd606528a099fb0cb23a)** · [Исходные STL и 3MF](../README.ru.md) · [Данные деталей](parts/STP-INDEX.csv) · [SHA-256](parts/SHA256SUMS)

Комплект соответствует версии от **25 декабря 2026 года**. Общий архив весит около 106 МиБ. Распакуйте его, затем откройте нужный из 11 ZIP-архивов. Группы сформированы по узлам робота. Номера столов указаны в [руководстве по печати](../README.ru.md).

| Скачать ZIP | Файлов | Состав | Размер |
| --- | ---: | --- | ---: |
| [01 · Лицевая панель](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-01-Face.zip) | 5 | Панель M4 с подсветкой, панель IMX219 без подсветки, глаз, держатель линзы и клюв | 4,5 МиБ |
| [02 · Верхняя крышка](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-02-UpperShell.zip) | 1 | Крышка с вентиляционной решёткой. Из-за большого числа граней открывайте её отдельно. | 13,4 МиБ |
| [03 · Голова и шея](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-03-HeadNeck.zip) | 6 | Нижняя крышка, общая крышка, механизмы наклона и поворота, два крепления шеи | 6,3 МиБ |
| [04 · Корпус](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-04-Body.zip) | 4 | Исходные половины корпуса, держатель аккумулятора и основание | 9,2 МиБ |
| [05 · Кнопки](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-05-Switches.zip) | 4 | Левые половины корпуса для квадратной и круглой кнопок и два соответствующих колпачка | 6,7 МиБ |
| [06 · Бедренные узлы](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-06-Hips.zip) | 6 | Боковые шарниры, поворотные детали и пластины с обеих сторон | 9,3 МиБ |
| [07 · Крышки бёдер](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-07-HipCovers.zip) | 2 | Правая и левая крышки | 7,4 МиБ |
| [08 · Ноги](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-08-Legs.zip) | 5 | Крепёжные пластины, опоры коленей и нога под алюминиевую вставку | 7,7 МиБ |
| [09 · Стопы](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-09-Feet.zip) | 6 | Правая и левая стопы, опорные пластины и подошвы | 12,4 МиБ |
| [10 · Кронштейны](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-10-RollerFrames.zip) | 2 | Правый и левый кронштейны роликов | 14,7 МиБ |
| [11 · Ролики](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/parts/Microduck-STP-1225-11-Rollers.zip) | 4 | Четыре ролика по исходным файлам STL | 15,3 МиБ |

## Редактирование

В каждом файле одно твёрдое тело с плоскими гранями. Единицы измерения — миллиметры. Координаты и ориентация взяты из исходного STL. Если модель не видна, выберите «Показать всё». Сборочные связи отсутствуют.

Для отверстия или паза создайте эскиз на плоскости и выполните вырез выдавливанием. Стенки отверстий состоят из плоских граней. Чтобы увеличить диаметр, вырежьте отверстие по новой окружности. Для уменьшения диаметра сначала заполните прежнее отверстие. Исходные эскизы, ограничения и история построения недоступны. Для печати используйте исходный 3MF с сохранёнными настройками.

## Проверка

29 декабря 2026 года 45 файлов из [списка STL](../FILE-MANIFEST.json) преобразованы в STEP AP214. Треугольники в одной плоскости объединены. Локальная правка сетки затронула только копии верхней крышки головы, обеих крышек бёдер и правой опорной пластины стопы.

При повторном открытии в Open CASCADE все **45 из 45** файлов содержали по одному корректному замкнутому телу. Габариты совпали с точностью до 0,001 мм. Наибольшее относительное изменение объёма составило около 0,00042 %. При двусторонней выборочной проверке исправленных участков наибольшее измеренное отклонение составило около 0,034 мм на верхней крышке головы. Перед изготовлением проверьте посадочные размеры и допуски.

[Держатель аккумулятора из демонстрации сборки](https://github.com/kissqy/Microduck-kissqy/raw/refs/heads/main/hardware/3d-print-frankenduck/STP/Assembly-Reference-Battery-Holder.zip) взят из [отдельной модели](../../../docs/assets/assembly-battery-holder.stl). По геометрии он отличается от детали для печати из группы 04. Общий архив содержит только 45 деталей из комплекта для печати.

В основе лежат Microduck от Pollen Robotics и доработки сообщества. Адаптация — kissqy. Авторство и условия лицензий сохранены. [Лицензии](../../../LICENSE)
