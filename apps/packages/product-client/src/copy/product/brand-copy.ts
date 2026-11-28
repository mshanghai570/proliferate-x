export const PRODUCT_DISPLAY_NAME = "Proliferate X" as const;

export function formatProductVersionLabel(version?: string | null): string {
  return `${PRODUCT_DISPLAY_NAME} v${version ?? "…"}`;
}
