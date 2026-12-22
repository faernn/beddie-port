/** Beddie's own identity. The engine underneath is VODKA and keeps its name in logs and file names. */
export const BRAND = {
  name: 'Beddie',
  /** On since 2.0.0: the updater asks for Beddie's own releases (`updater.rs` REPO), never VODKA's. */
  updates: true,
  /** Off in 2.0: a new version shows as a dot on ⋯ and an entry in its menu, not as a banner over the looks. */
  updateBanner: false,
}
