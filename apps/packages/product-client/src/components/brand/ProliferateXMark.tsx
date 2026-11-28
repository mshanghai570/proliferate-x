import brandIcon from "../../assets/brand/proliferate-x-icon.png";
import { twMerge } from "#product/primitives/utils/tw-merge";

/**
 * The Proliferate X brand mark. The supplied raster icon is the single source
 * for the app icon and every in-app brand surface; `className` controls its
 * rendered size through the product icon utilities (`icon-display`, etc.).
 */
export function ProliferateXMark({ className }: { className?: string }) {
  return (
    <img
      alt=""
      aria-hidden="true"
      className={twMerge("size-[1em] shrink-0 object-contain", className)}
      draggable={false}
      src={brandIcon}
    />
  );
}
