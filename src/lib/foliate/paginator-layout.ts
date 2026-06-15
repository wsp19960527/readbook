export const PAGINATED_MAX_INLINE_SIZE = 720;
export const PAGINATED_TWO_COLUMN_MIN_WIDTH = 1440;

/** Paginated mode: 1 column up to 1440px, 2 columns when wider. */
export function resolvePaginatedColumnCount(readerWidth: number): 1 | 2 {
  return readerWidth > PAGINATED_TWO_COLUMN_MIN_WIDTH ? 2 : 1;
}
