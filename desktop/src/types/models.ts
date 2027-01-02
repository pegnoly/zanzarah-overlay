export type MagicElementType =
  | "None"
  | "Nature"
  | "Air"
  | "Water"
  | "Light"
  | "Energy"
  | "Psi"
  | "Stone"
  | "Ice"
  | "Fire"
  | "Dark"
  | "Chaos"
  | "Metall"
  | "Joker"
  | "Sand"
  | "FirstUnknown"
  | "SecondUnknown"
  | "Vacuum"
  | "Error";

export interface MagicSlotModel {
  first_element: MagicElementType;
  second_element: MagicElementType;
  third_element: MagicElementType;
}

export interface Magic {
  level: number;
  first_active_slot: MagicSlotModel;
  first_passive_slot: MagicSlotModel;
  second_active_slot: MagicSlotModel;
  second_passive_slot: MagicSlotModel;
}

export interface Magics {
  types: Magic[];
}

export enum WizformElementType {
  None = -1,
  NeutralOne = 0,
  Nature = 1,
  Air = 2,
  Water = 3,
  Light = 4,
  Energy = 5,
  Psi = 6,
  Stone = 7,
  Ice = 8,
  Fire = 9,
  Dark = 10,
  Chaos = 11,
  Metall = 12,
  NeutralTwo = 13,
  Custom1 = 14,
  Custom2 = 15,
  Custom3 = 16,
  Custom4 = 17,
  Custom5 = 18,
}

/** Mirrors the `Model` returned by `load_wizforms` (`WizformModel`). */
export interface WizformModel {
  id: number;
  element: WizformElementType;
  magics: Magics;
  number: number;
  hp: number;
  speed: number;
  defense: number;
  attack: number;
  evolution_form: number;
  evolution_name: string | null;
  previous_form: number | null;
  previous_form_name: string | null;
  evolution_level: number;
  exp_modifier: number;
  enabled: boolean;
  description: string;
  name: string;
}

export interface WizformPreviewModel {
  id: number;
  number: number;
  icon_path: string;
  name: string;
}

/** Mirrors the `WizformLocationEntry` returned by `load_wizform_locations`. */
export interface WizformLocationEntry {
  location_id: number;
  section_id: number;
  name: string;
}

/** Mirrors the `LocationModel` returned by `load_section_locations`. */
export interface LocationModel {
  id: number;
  section_id: number;
  name: string;
}

/** Mirrors the `LocationWizformEntry` returned by `load_location_wizforms`. */
export interface LocationWizformEntry {
  number: number;
  name: string;
  element: WizformElementType;
  icon_path: string;
}