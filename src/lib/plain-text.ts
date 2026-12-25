/** Without accents and capitals, for searching. */
export const plainText = (text: string) => text.normalize("NFD").replace(/\p{M}/gu, "").replace(/đ/gi, "d").toLowerCase();
