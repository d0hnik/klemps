import {
  useGetUserSettingsQuery,
  useUpdateUserSettingsMutation,
} from "../../api/user_settings";
import { SettingsRow } from "./SettingsRow";

type SettingsModalProps = {
  open: boolean;
  onClose: () => void;
};

const toggleOptions = [
  { label: "On", value: true },
  { label: "Off", value: false },
];

export function SettingsModal({ open, onClose }: SettingsModalProps) {
  const { data: settings } = useGetUserSettingsQuery(undefined, {
    skip: !open,
  });

  const [updateSettings, { isLoading: isUpdating }] =
    useUpdateUserSettingsMutation();

  if (!open || !settings) {
    return null;
  }

  return (
    <div
      className="
        fixed inset-0 z-50
        flex items-center justify-center
        bg-black/60 px-4
      "
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-title"
      onClick={onClose}
    >
      <div
        className="
          w-full max-w-md
          rounded-2xl border-2 border-[var(--color-panel)]
          bg-[var(--color-dark-bg)] p-6 text-white
          shadow-2xl
        "
        onClick={(e) => e.stopPropagation()}
      >
        <div className="grid grid-cols-[1fr_auto_1fr] items-center mb-5">
          <div></div>
          <h2 id="settings-title" className="text-3xl font-bold">
            SETTINGS
          </h2>
          <div className="flex justify-end">
            <button
              type="button"
              aria-label="Close settings"
              onClick={onClose}
              className="
    flex h-8 w-8 items-center justify-center
    cursor-pointer rounded border-2
    border-[var(--color-panel)]
    bg-red-600 text-2xl text-white
  "
            >
              x
            </button>
          </div>
        </div>
        <div className="flex flex-col gap-5">
          <SettingsRow
            label="Sound"
            value={settings.sound_enabled}
            options={toggleOptions}
            onChange={(value) => updateSettings({ sound_enabled: value })}
            disabled={isUpdating}
          />

          <SettingsRow
            label="Music"
            value={settings.music_enabled}
            options={toggleOptions}
            onChange={(value) => updateSettings({ music_enabled: value })}
            disabled={isUpdating}
          />

          <SettingsRow
            label="Language"
            value={settings.user_language}
            options={[
              { label: "ET", value: "et" },
              { label: "EN", value: "en" },
              { label: "RU", value: "ru" },
            ]}
            onChange={(value) => updateSettings({ user_language: value })}
            disabled={isUpdating}
          />
        </div>
      </div>
    </div>
  );
}
