lz_ui::actions!(
    show_control,
    [
        /// `File` → `New` (E4 F1 S1).
        NewShow,
        /// `File` → `Open…` (E4 F1 S2).
        OpenShow,
        /// `File` → `Save` (E4 F1 S3).
        SaveShow,
        /// `File` → `Save As…` (E4 F1 S3).
        SaveShowAs,
        /// `File` → `Auto-Save` (E4 F1 S4).
        ToggleAutoSave,
        /// `File` → `Quit` (E4 F1 S6).
        Quit,
        /// `Edit` → `Edit Mode` (E1 F2 S1).
        ToggleEditMode,
        /// `Edit` → `Add Button` (E3 F2 S1).
        AddButton,
        /// `Edit` → `Grid Size…` (E3 F1 S1).
        OpenGridSize,
        /// `View` → `Theme` → `Auto` (E1 F4 S1).
        UseAutoTheme,
        /// `View` → `Theme` → `Dark` (E1 F4 S1).
        UseDarkTheme,
        /// `View` → `Theme` → `Light` (E1 F4 S1).
        UseLightTheme,
        /// `Show` → `Settings…` (E2 F1).
        OpenSettings,
        /// `Help` → `About Lasergraph Show-Control` (E1 F3 S1).
        About,
    ]
);
