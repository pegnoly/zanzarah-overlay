import {WizformElementType} from "@/types/models.ts";

export enum LanguageType {
    Ru,
    En
}

type AppLocalizationElement = {
    elements: Map<WizformElementType, string>
}

type AppLocalization = {
    locales: Map<LanguageType, AppLocalizationElement>,

    getWizformElementName: (language: LanguageType, element: WizformElementType) => string|undefined;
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
            ])
        }]
    ]),
    getWizformElementName(language, element): string|undefined {
        return this.locales.get(language)?.elements.get(element)
    }
} satisfies AppLocalization
export default Localization