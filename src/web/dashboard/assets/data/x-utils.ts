import Alpine from "alpinejs";

Alpine.data("utils", () => ({
  toasts: [] as { text: string; type: string }[],

  currency(value = 0, locale = "es-CO", currency = "COP") {
    return new Intl.NumberFormat(locale, {
      style: "currency",
      currency: currency,
    }).format(value);
  },
  date(value: string | number | Date, locale = "es-CO") {
    let date = new Date(value);
    return new Intl.DateTimeFormat(locale, {
      dateStyle: "full",
      timeStyle: "medium",
    }).format(date);
  },
  toast(text: string, type: string) {
    this.toasts.push({ text, type });
    setTimeout(() => {
      this.toasts = this.toasts.filter((t) => t.text !== text);
    }, 5000);
  },
  clipboard(text: string) {
    navigator.clipboard.writeText(text);
    this.toast("Elemento copiado al portapapeles", "primary");
  },
}));
