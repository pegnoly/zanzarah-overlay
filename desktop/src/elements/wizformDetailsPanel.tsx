import { convertFileSrc } from "@tauri-apps/api/core";
import { useQuery } from "@tanstack/react-query";
import { useParams } from "react-router-dom";
import activeAir from "@/assets/active/Air.svg";
import activeChaos from "@/assets/active/Chaos.svg";
import activeDark from "@/assets/active/Dark.svg";
import activeEnergy from "@/assets/active/Energy.svg";
import activeFire from "@/assets/active/Fire.svg";
import activeFirstUnknown from "@/assets/active/FirstUnknown.svg";
import activeIce from "@/assets/active/Ice.svg";
import activeJoker from "@/assets/active/Joker.svg";
import activeLight from "@/assets/active/Light.svg";
import activeMetall from "@/assets/active/Metall.svg";
import activeNature from "@/assets/active/Nature.svg";
import activePsi from "@/assets/active/Psi.svg";
import activeSand from "@/assets/active/Sand.svg";
import activeSecondUnknown from "@/assets/active/SecondUnknown.svg";
import activeStone from "@/assets/active/Stone.svg";
import activeVacuum from "@/assets/active/Vacuum.svg";
import activeWater from "@/assets/active/Water.svg";
import passiveAir from "@/assets/passive/Air.svg";
import passiveChaos from "@/assets/passive/Chaos.svg";
import passiveDark from "@/assets/passive/Dark.svg";
import passiveEnergy from "@/assets/passive/Energy.svg";
import passiveFire from "@/assets/passive/Fire.svg";
import passiveFirstUnknown from "@/assets/passive/FirstUnknown.svg";
import passiveIce from "@/assets/passive/Ice.svg";
import passiveJoker from "@/assets/passive/Joker.svg";
import passiveLight from "@/assets/passive/Light.svg";
import passiveMetall from "@/assets/passive/Metall.svg";
import passiveNature from "@/assets/passive/Nature.svg";
import passivePsi from "@/assets/passive/Psi.svg";
import passiveSand from "@/assets/passive/Sand.svg";
import passiveSecondUnknown from "@/assets/passive/SecondUnknown.svg";
import passiveStone from "@/assets/passive/Stone.svg";
import passiveVacuum from "@/assets/passive/Vacuum.svg";
import passiveWater from "@/assets/passive/Water.svg";
import { api } from "@/api/commands";
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/components/ui/tabs";
import Localization, { LanguageType } from "@/locale";
import type {
  MagicElementType,
  MagicSlotModel,
  WizformLocationEntry,
} from "@/types/models";

const ACTIVE_ELEMENT_ICONS: Partial<Record<MagicElementType, string>> = {
  Nature: activeNature,
  Air: activeAir,
  Water: activeWater,
  Light: activeLight,
  Energy: activeEnergy,
  Psi: activePsi,
  Stone: activeStone,
  Ice: activeIce,
  Fire: activeFire,
  Dark: activeDark,
  Chaos: activeChaos,
  Metall: activeMetall,
  Joker: activeJoker,
  Sand: activeSand,
  FirstUnknown: activeFirstUnknown,
  SecondUnknown: activeSecondUnknown,
  Vacuum: activeVacuum,
};

const PASSIVE_ELEMENT_ICONS: Partial<Record<MagicElementType, string>> = {
  Nature: passiveNature,
  Air: passiveAir,
  Water: passiveWater,
  Light: passiveLight,
  Energy: passiveEnergy,
  Psi: passivePsi,
  Stone: passiveStone,
  Ice: passiveIce,
  Fire: passiveFire,
  Dark: passiveDark,
  Chaos: passiveChaos,
  Metall: passiveMetall,
  Joker: passiveJoker,
  Sand: passiveSand,
  FirstUnknown: passiveFirstUnknown,
  SecondUnknown: passiveSecondUnknown,
  Vacuum: passiveVacuum,
};

interface MagicSlotProps {
  slot: MagicSlotModel;
  kind: "active" | "passive";
  label: string;
}

function groupLocationsBySection(locations: WizformLocationEntry[]) {
  const groups = new Map<number, WizformLocationEntry[]>();
  for (const location of locations) {
    const group = groups.get(location.section_id) ?? [];
    group.push(location);
    groups.set(location.section_id, group);
  }
  return Array.from(groups.entries());
}

function MagicSlot({ slot, kind, label }: MagicSlotProps) {
  const icons = kind === "active" ? ACTIVE_ELEMENT_ICONS : PASSIVE_ELEMENT_ICONS;
  const elements = [slot.first_element, slot.second_element, slot.third_element];

  return (
    <div className="flex flex-col items-center gap-0.5">
      <span className="whitespace-nowrap text-[10px] leading-none text-white/50">
        {label}
      </span>
      <div className="flex items-center gap-1">
        {elements.map((element, index) => {
          const icon = icons[element];
          if (!icon) {
            return null;
          }
          return (
            <img
              alt={element}
              className="size-4 [image-rendering:pixelated]"
              key={`${element}-${index}`}
              src={icon}
              title={element}
            />
          );
        })}
      </div>
    </div>
  );
}

export function WizformDetailsPanel() {
  const { number: numberParam } = useParams<{ number: string }>();
  const number = numberParam ? Number(numberParam) : Number.NaN;
  const isValidNumber = Number.isInteger(number) && number > 0;

  const wizformQuery = useQuery({
    queryKey: api.wizformQueryKey(number),
    queryFn: () => api.loadWizform(number),
    enabled: isValidNumber,
  });

  const iconsDirQuery = useQuery({
    queryKey: api.wizformIconsDirQueryKey(),
    queryFn: () => api.getWizformIconsDir(),
  });

  const locationsQuery = useQuery({
    queryKey: api.wizformLocationsQueryKey(number),
    queryFn: () => api.loadWizformLocations(number),
    enabled: isValidNumber,
  });

  if (!isValidNumber) {
    return (
      <p className="text-sm text-white/60">Invalid wizform number.</p>
    );
  }

  if (wizformQuery.isPending) {
    return <p className="text-sm text-white/60">Loading wizform...</p>;
  }

  if (wizformQuery.error) {
    return (
      <p className="text-sm text-red-300">
        Could not load wizform: {wizformQuery.error.message}
      </p>
    );
  }

  const wizform = wizformQuery.data;
  if (!wizform) {
    return <p className="text-sm text-white/60">Wizform not found.</p>;
  }

  const elementName =
    Localization.getWizformElementName(LanguageType.Ru, wizform.element) ??
    `Element ${wizform.element}`;
  const iconPath = iconsDirQuery.data
    ? `${iconsDirQuery.data}${wizform.number}.bmp`
    : null;
  const stats = [
    { label: Localization.getUiElementName(LanguageType.Ru, "hp"), value: wizform.hp },
    { label: Localization.getUiElementName(LanguageType.Ru, "speed"), value: wizform.speed },
    { label: Localization.getUiElementName(LanguageType.Ru, "defense"), value: wizform.defense },
    { label: Localization.getUiElementName(LanguageType.Ru, "attack"), value: wizform.attack },
    { label: Localization.getUiElementName(LanguageType.Ru, "evo_level"), value: wizform.evolution_level },
    { label: Localization.getUiElementName(LanguageType.Ru, "exp_modifier"), value: wizform.exp_modifier },
  ];

  return (
    <div className="flex flex-col gap-6">
      <header className="flex items-start gap-4 border-b border-white/10 pb-4">
        {iconPath && (
          <div className="flex size-24 shrink-0 items-center justify-center rounded-md border border-white/10 bg-white/3 p-2">
            <img
              alt={wizform.name}
              className="max-h-full max-w-full object-contain [image-rendering:pixelated]"
              src={convertFileSrc(iconPath)}
            />
          </div>
        )}
        <div className="min-w-0">
          <h1 className="text-xl font-semibold tracking-tight">{wizform.name}</h1>
          <p className="mt-1 text-xs uppercase tracking-widest text-white/45">
            #{wizform.number} · {elementName}
          </p>
        </div>
      </header>

      <section>
        <h2 className="mb-2 text-xs font-semibold uppercase tracking-widest text-white/50">
          {Localization.getUiElementName(LanguageType.Ru, "stats")}
        </h2>
        <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-sm">
          {stats.map((stat) => (
            <div
              className="flex items-baseline justify-between gap-2 rounded-md border border-white/10 bg-white/3 px-3 py-2"
              key={stat.label}
            >
              <dt className="text-white/55">{stat.label}</dt>
              <dd className="font-medium">{stat.value}</dd>
            </div>
          ))}
        </dl>
      </section>

      {(wizform.previous_form_name || wizform.evolution_name) && (
        <section>
          <h2 className="mb-2 text-xs font-semibold uppercase tracking-widest text-white/50">
            {Localization.getUiElementName(LanguageType.Ru, "evolutions")}
          </h2>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-sm">
            {wizform.previous_form_name && (
              <div className="rounded-md border border-white/10 bg-white/3 px-3 py-2">
                <dt className="text-xs text-white/55">{Localization.getUiElementName(LanguageType.Ru, "prev_form")}</dt>
                <dd className="mt-0.5 font-medium">
                  {wizform.previous_form_name}
                </dd>
              </div>
            )}
            {wizform.evolution_name && (
              <div className="rounded-md border border-white/10 bg-white/3 px-3 py-2">
                <dt className="text-xs text-white/55">{Localization.getUiElementName(LanguageType.Ru, "evo_form")}</dt>
                <dd className="mt-0.5 font-medium">{wizform.evolution_name}</dd>
              </div>
            )}
          </dl>
        </section>
      )}

      <section>
        <h2 className="mb-2 text-xs font-semibold uppercase tracking-widest text-white/50">
          {Localization.getUiElementName(LanguageType.Ru, "description")}
        </h2>
        <p className="text-sm leading-relaxed text-white/75">
          {wizform.description || "No description."}
        </p>
      </section>

      <Tabs className="gap-4" defaultValue="magics">
        <TabsList className="w-full justify-start border-b border-white/10" variant="line">
          <TabsTrigger
            className="h-8 flex-none px-3 text-xs font-semibold uppercase tracking-widest text-white/50 hover:text-white/75 data-active:text-white"
            value="magics"
          >
            {Localization.getUiElementName(LanguageType.Ru, "magic_slots")}
          </TabsTrigger>
          <TabsTrigger
            className="h-8 flex-none px-3 text-xs font-semibold uppercase tracking-widest text-white/50 hover:text-white/75 data-active:text-white"
            value="locations"
          >
            {Localization.getUiElementName(LanguageType.Ru, "locations")}
          </TabsTrigger>
        </TabsList>

        <TabsContent className="pt-1" value="magics">
          <section>
            {/*<h2 className="mb-2 text-xs font-semibold uppercase tracking-widest text-white/50">*/}
            {/*  {Localization.getUiElementName(LanguageType.Ru, "magics")}*/}
            {/*</h2>*/}
            {wizform.magics.types.length > 0 ? (
              <div className="flex flex-wrap justify-center gap-2">
                {wizform.magics.types.map((magic, index) => (
                  <div
                    className="w-[calc((100%-1.5rem)/4)] rounded-md border border-white/10 bg-white/3 px-3 py-2 text-sm"
                    key={`${magic.level}-${index}`}
                  >
                    <p className="mb-1 font-medium">{`${Localization.getUiElementName(LanguageType.Ru, "level")} ${magic.level}`}</p>
                    <div className="grid grid-cols-2 gap-x-4 gap-y-2 text-xs text-white/65">
                      <MagicSlot kind="active" label={Localization.getUiElementName(LanguageType.Ru, "first_active")!} slot={magic.first_active_slot} />
                      <MagicSlot kind="passive" label={Localization.getUiElementName(LanguageType.Ru, "first_passive")!} slot={magic.first_passive_slot} />
                      <MagicSlot kind="active" label={Localization.getUiElementName(LanguageType.Ru, "second_active")!} slot={magic.second_active_slot} />
                      <MagicSlot kind="passive" label={Localization.getUiElementName(LanguageType.Ru, "second_passive")!} slot={magic.second_passive_slot} />
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <p className="text-sm text-white/60">No magic slots.</p>
            )}
          </section>
        </TabsContent>

        <TabsContent className="pt-1" value="locations">
          <section>
            {/*<h2 className="mb-2 text-xs font-semibold uppercase tracking-widest text-white/50">*/}
            {/*  {Localization.getUiElementName(LanguageType.Ru, "locations")}*/}
            {/*</h2>*/}
            {locationsQuery.isPending ? (
              <p className="text-sm text-white/60">Loading locations...</p>
            ) : locationsQuery.error ? (
              <p className="text-sm text-red-300">
                Could not load locations: {locationsQuery.error.message}
              </p>
            ) : locationsQuery.data.length === 0 ? (
              <p className="text-sm text-white/60">No locations.</p>
            ) : (
              <div className="flex flex-col gap-5">
                {groupLocationsBySection(locationsQuery.data).map(([sectionId, locations]) => (
                  <div className="flex flex-col gap-1.5" key={sectionId}>
                    <h3 className="border-l-2 border-white/50 pl-2 text-sm font-semibold uppercase tracking-wider text-white/90">
                      {Localization.getLocationSectionName(LanguageType.Ru, sectionId)}
                    </h3>
                    <ul className="flex flex-col gap-1 pl-4 text-sm text-white/70">
                      {locations.map((location) => (
                        <li key={location.location_id}>{location.name}</li>
                      ))}
                    </ul>
                  </div>
                ))}
              </div>
            )}
          </section>
        </TabsContent>
      </Tabs>
    </div>
  );
}

export default WizformDetailsPanel;
