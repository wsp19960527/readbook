import { describe, expect, it } from "vitest";
import {
  PAGINATED_TWO_COLUMN_MIN_WIDTH,
  resolvePaginatedColumnCount,
} from "./paginator-layout";

describe("resolvePaginatedColumnCount", () => {
  it("uses one column at or below 1440px", () => {
    expect(resolvePaginatedColumnCount(720)).toBe(1);
    expect(resolvePaginatedColumnCount(PAGINATED_TWO_COLUMN_MIN_WIDTH)).toBe(1);
  });

  it("uses two columns above 1440px", () => {
    expect(resolvePaginatedColumnCount(PAGINATED_TWO_COLUMN_MIN_WIDTH + 1)).toBe(2);
    expect(resolvePaginatedColumnCount(1920)).toBe(2);
  });
});
