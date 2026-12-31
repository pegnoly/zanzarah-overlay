import {WizformElementType} from "@/types/models.ts";

export enum LanguageType {
    Ru,
    En
}

type AppLocalizationElement = {
    elements: Map<WizformElementType, string>,

    ui_elements: Map<string, string>,
}

type AppLocalization = {
    locales: Map<LanguageType, AppLocalizationElement>,

    getWizformElementName: (language: LanguageType, element: WizformElementType) => string|undefined;
    getUiElementName: (language: LanguageType, element: string) => string|undefined;
}

const Localization = {
    locales: new Map([
        [LanguageType.Ru, {
            elements: new Map([
                [WizformElementType.Air, "Воздух"],
                [WizformElementType.Chaos, "Хаос"],
                [WizformElementType.None, "Все стихии"],
                [WizformElementType.Stone, "Камень"],
                [WizformElementType.Dark, "Тьма"],
                [WizformElementType.Energy, "Энергия"],
                [WizformElementType.Fire, "Огонь"],
                [WizformElementType.Nature, "Природа"],
                [WizformElementType.Water, "Вода"],
                [WizformElementType.Light, "Свет"],
                [WizformElementType.Metall, "Металл"],
                [WizformElementType.NeutralTwo, "Нейтрал"],
                [WizformElementType.Custom1, "Песок"],
                [WizformElementType.Custom4, "Вакуум"],
                [WizformElementType.Psi, "Пси"],
                [WizformElementType.Ice, "Лёд"]
            ]),
            ui_elements: new Map([
                ["stats", "Характеристики"],
                ["hp", "Здоровье"],
                ["defense", "Защита"],
                ["attack", "Атака"],
                ["speed", "Скорость"],
                ["evo_level", "Уровень эволюции"],
                ["exp_modifier", "Скорость повышения уровня"],
                ["evolutions", "Эволюции"],
                ["evo_form", "Эволюционирует в"],
                ["prev_form", "Эволюционирует из"],
                ["description", "Описание"],
                ["magics", "Прогресс уровней магии"],
                ["level", "Уровень"],
                ["first_active", "Активное 1"],
                ["second_active", "Активное 2"],
                ["first_passive", "Пассивное 1"],
                ["second_passive", "Пассивное 2"]
            ])
        }]
    ]),
    getWizformElementName(language, element): string|undefined {
        return this.locales.get(language)?.elements.get(element);
    },
    getUiElementName(language, element): string|undefined {
        return this.locales.get(language)?.ui_elements.get(element);
    }
} satisfies AppLocalization
export default Localization