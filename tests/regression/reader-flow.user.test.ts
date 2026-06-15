import { describe, expect, it, beforeEach } from "vitest";
import {
  DEFAULT_READER_PREFERENCES,
  getReaderFlow,
  getReaderFontSize,
  getReaderLineHeight,
  getReaderPreferences,
  getReaderTheme,
  patchReaderPreferences,
  setReaderFlow,
  setReaderFontSize,
  setReaderLineHeight,
  setReaderTheme,
} from "../../src/lib/reader-preferences";

describe("用户故事：阅读偏好应在所有书籍间保持一致", () => {
  beforeEach(() => {
    localStorage.clear();
  });

  it("默认分页、浅色、18px、1.8 行距", () => {
    expect(getReaderPreferences()).toEqual(DEFAULT_READER_PREFERENCES);
  });

  it("在 A 书设为滚动后，打开 B 书仍应是滚动", () => {
    setReaderFlow("scrolled");
    expect(getReaderFlow()).toBe("scrolled");
  });

  it("主题、字号、行距修改后全局生效", () => {
    setReaderTheme("dark");
    setReaderFontSize(22);
    setReaderLineHeight(2.0);

    expect(getReaderTheme()).toBe("dark");
    expect(getReaderFontSize()).toBe(22);
    expect(getReaderLineHeight()).toBe(2);
  });

  it("搜索选项应全局持久化", () => {
    patchReaderPreferences({ searchCaseInsensitive: false, searchWholeWord: true });
    expect(getReaderPreferences().searchCaseInsensitive).toBe(false);
    expect(getReaderPreferences().searchWholeWord).toBe(true);
  });

  it("一次 patch 后读取完整偏好", () => {
    patchReaderPreferences({ theme: "sepia", fontSize: 20, searchWholeWord: true });
    expect(getReaderPreferences()).toMatchObject({
      flow: "paginated",
      theme: "sepia",
      fontSize: 20,
      lineHeight: 1.8,
      searchCaseInsensitive: true,
      searchWholeWord: true,
    });
  });

  it("非法字号会被限制在合理范围", () => {
    setReaderFontSize(99);
    expect(getReaderFontSize()).toBe(28);
  });
});
