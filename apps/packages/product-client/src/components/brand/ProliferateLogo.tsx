import { PRODUCT_DISPLAY_NAME } from "#product/copy/product/brand-copy";
import { ProliferateXMark } from "#product/components/brand/ProliferateXMark";

export function ProliferateLogo() {
  return (
    <div className="flex items-center gap-3 text-hero">
      <ProliferateXMark className="icon-large" />
      <span className="font-['Manrope_Variable',Manrope,sans-serif] font-medium tracking-wide text-foreground">
        {PRODUCT_DISPLAY_NAME}
      </span>
    </div>
  );
}
