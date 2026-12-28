import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { MockBackendGateway } from "./gateway/MockBackendGateway";
import { noopWindowBridge, type WindowBridge } from "./gateway/WindowBridge";
import type { RewriteResult } from "./types/contracts";

describe("TuringPrompt App (UI -> BackendGateway seam)", () => {
  it("Slice 1: first-run unconfigured state auto-shows demo example, setup CTA, and expandable references with external link", async () => {
    const user = userEvent.setup();
    const gateway = new MockBackendGateway({
      delayMs: 0,
      settings: {
        active_provider: "api",
        api_preset: "deepseek",
        api_key: "",
      },
      providers: [
        { id: "api", label: "OpenAI 兼容 API", available: false, detail: "尚未配置 API Key" },
        { id: "codex-cli", label: "Codex CLI", available: false, detail: "未检测到 codex 命令" },
        { id: "agy-cli", label: "AGY CLI", available: false, detail: "未检测到 agy 命令" },
        { id: "claude-cli", label: "Claude CLI", available: false, detail: "未检测到 claude 命令" },
      ],
    });

    render(<App gateway={gateway} windowBridge={noopWindowBridge} />);

    // Auto-shows built-in demo example
    expect(await screen.findByText("让这类闪退以后都不再发生。")).toBeInTheDocument();
    expect(screen.getByText(/先复现这次闪退/)).toBeInTheDocument();

    // Highlights keyword with visual emphasis
    const highlight = screen.getByText("回归测试");
    expect(highlight.tagName.toLowerCase()).toBe("mark");

    // Shows friendly first-run setup CTA
    expect(screen.getByRole("button", { name: /配置.*Key|去配置/i })).toBeInTheDocument();

    // Expandable 参考 ··· drawer displays hydrated source details & triggers openExternalUrl
    const refToggle = screen.getByRole("button", { name: /参考/ });
    await user.click(refToggle);

    expect(
      await screen.findByText("X (@poteto) · Agent Debugging Thread"),
    ).toBeInTheDocument();
    expect(screen.getByText("根治一类问题，而非只修表面症状")).toBeInTheDocument();
    expect(
      screen.getByText(/将笼统的“修一下闪退”升级为复现/),
    ).toBeInTheDocument();

    const openLinkBtn = screen.getByRole("button", { name: /查看原文|原文/ });
    await user.click(openLinkBtn);

    await waitFor(() => {
      expect(gateway.openedUrls).toEqual([
        "https://x.com/poteto/status/1890420000000000001",
      ]);
    });
  });

  it("Slice 2: Enter submits prompt, shows waveform loading with zero voice controls, renders highlights, and copies pure prompt text only", async () => {
    const user = userEvent.setup();
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });

    const hideWindow = vi.fn().mockResolvedValue(undefined);
    const bridge: WindowBridge = {
      ...noopWindowBridge,
      hideWindow,
    };

    let resolveRewrite!: (res: RewriteResult) => void;
    const gateway = new MockBackendGateway({
      delayMs: 0,
      settings: {
        active_provider: "api",
        api_preset: "deepseek",
        api_key: "sk-test-123",
        pinned: false,
      },
    });
    const originalRewrite = gateway.rewritePrompt.bind(gateway);
    vi.spyOn(gateway, "rewritePrompt").mockImplementation(async (req) => {
      const result = await originalRewrite(req);
      return await new Promise<RewriteResult>((resolve) => {
        resolveRewrite = () => resolve(result);
      });
    });

    render(<App gateway={gateway} windowBridge={bridge} />);

    const input = await screen.findByPlaceholderText("再来一句...");
    // Zero voice / microphone buttons anywhere in the UI
    expect(screen.queryByRole("button", { name: /语音|听写|麦克风|voice|mic/i })).not.toBeInTheDocument();

    // Shift+Enter inserts newline without submitting
    await user.type(input, "帮我重构登录{Shift>}{Enter}{/Shift}顺便修一下超时");
    expect(gateway.rewriteCalls).toHaveLength(0);

    // Enter submits
    await user.keyboard("{Enter}");

    // Waveform enters animated loading state
    expect(await screen.findByRole("status", { name: "正在润色" })).toBeInTheDocument();
    expect(gateway.rewriteCalls).toHaveLength(1);
    expect(gateway.rewriteCalls[0]).toMatchObject({
      raw_prompt: "帮我重构登录\n顺便修一下超时",
      language_mode: "auto",
      provider_id: "api",
      variation_seed: 0,
    });

    // Resolve rewrite
    resolveRewrite({} as RewriteResult);

    expect(await screen.findByText("让这类问题以后都不再发生。")).toBeInTheDocument();
    expect(screen.queryByRole("status", { name: "正在润色" })).not.toBeInTheDocument();

    const marks = screen.getAllByText(/共同根因|回归测试/);
    expect(marks.some((el) => el.tagName.toLowerCase() === "mark")).toBe(true);

    // One-click copy writes ONLY pure prompt text (headline + body, no reference info)
    const copyBtn = screen.getByRole("button", { name: /复制/ });
    await user.click(copyBtn);

    await waitFor(() => {
      expect(writeText).toHaveBeenCalledTimes(1);
    });
    const copied = writeText.mock.calls[0][0] as string;
    expect(copied).toContain("让这类问题以后都不再发生。");
    expect(copied).toContain("帮我重构登录\n顺便修一下超时");
    expect(copied).not.toContain("X (@poteto)");
    expect(copied).not.toContain("https://");
    expect(await screen.findByText("已复制")).toBeInTheDocument();
  });

  it("Slice 3: toggles 参考 drawer open/closed, opens external source URL, and re-rolls via 换一版 with incremented variation_seed", async () => {
    const user = userEvent.setup();
    const gateway = new MockBackendGateway({
      delayMs: 0,
      settings: {
        active_provider: "api",
        api_preset: "deepseek",
        api_key: "sk-live-key",
      },
    });

    render(<App gateway={gateway} windowBridge={noopWindowBridge} />);

    const input = await screen.findByPlaceholderText("再来一句...");
    await user.type(input, "优化这个接口性能{Enter}");

    expect(await screen.findByText("让这类问题以后都不再发生。")).toBeInTheDocument();
    expect(gateway.rewriteCalls[0].variation_seed).toBe(0);

    // Toggle references drawer open, verify source details, click external link, then toggle closed
    const refBtn = screen.getByRole("button", { name: /参考/ });
    await user.click(refBtn);
    expect(refBtn).toHaveAttribute("aria-expanded", "true");
    expect(await screen.findByText(/Latent Space Podcast/)).toBeInTheDocument();

    const linkButtons = screen.getAllByRole("button", { name: /查看原文/ });
    await user.click(linkButtons[1]);
    expect(gateway.openedUrls).toContain("https://www.latent.space/p/lauren-tan-poteto");

    await user.click(refBtn);
    expect(refBtn).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByText(/Latent Space Podcast/)).not.toBeInTheDocument();

    // Click 换一版 -> re-runs rewritePrompt with same raw_prompt and incremented variation_seed
    const rerollBtn = screen.getByRole("button", { name: /换一版|重新润色/ });
    await user.click(rerollBtn);

    expect(await screen.findByText("划清改动边界，用可验证标准一次做对。")).toBeInTheDocument();
    expect(gateway.rewriteCalls).toHaveLength(2);
    expect(gateway.rewriteCalls[1]).toMatchObject({
      raw_prompt: "优化这个接口性能",
      variation_seed: 1,
    });
  });

  it("Slice 4: collapsible history supports load, quick copy, and clear; principles browser supports listing and custom JSON import validation", async () => {
    const user = userEvent.setup();
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });

    const historyItem: RewriteResult = {
      id: "hist-1",
      created_at: "2026-01-01T10:00:00.000Z",
      raw_prompt: "给支付接口加幂等",
      headline: "用幂等键和重放测试锁死重复扣款风险。",
      body: "要求客户端携带唯一幂等键，服务端在事务内记录键状态并返回首次结果。补齐并发重放测试验证重复提交不会二次扣款。",
      highlights: ["幂等键", "并发重放测试"],
      references: [],
      provider_used: "deepseek",
      is_demo: false,
    };

    const gateway = new MockBackendGateway({
      delayMs: 0,
      settings: {
        active_provider: "api",
        api_preset: "deepseek",
        api_key: "sk-live-key",
        pinned: true,
      },
      initialHistory: [historyItem],
    });

    render(<App gateway={gateway} windowBridge={noopWindowBridge} />);

    // History is collapsed by default
    expect(screen.queryByText("用幂等键和重放测试锁死重复扣款风险。")).not.toBeInTheDocument();

    // Open history drawer
    await user.click(await screen.findByRole("button", { name: /历史/ }));
    expect(await screen.findByText("给支付接口加幂等")).toBeInTheDocument();

    // Quick copy directly from history
    await user.click(screen.getByRole("button", { name: /复制该条历史/ }));
    await waitFor(() => {
      expect(writeText).toHaveBeenCalledWith(
        "用幂等键和重放测试锁死重复扣款风险。\n\n要求客户端携带唯一幂等键，服务端在事务内记录键状态并返回首次结果。补齐并发重放测试验证重复提交不会二次扣款。",
      );
    });

    // Click history item to load into main stage
    await user.click(screen.getByRole("button", { name: /给支付接口加幂等/ }));
    expect(await screen.findByText("用幂等键和重放测试锁死重复扣款风险。")).toBeInTheDocument();

    // Re-open history and clear
    await user.click(screen.getByRole("button", { name: /历史/ }));
    await user.click(await screen.findByRole("button", { name: /清空历史/ }));
    expect(await screen.findByText(/暂无历史记录/)).toBeInTheDocument();

    // Open principles browser
    await user.click(screen.getByRole("button", { name: /心法/ }));
    expect(await screen.findByText("根治一类问题，而非只修表面症状")).toBeInTheDocument();
    expect(screen.getByText("先给可验证的完成标准，再让 Agent 动工")).toBeInTheDocument();

    // Import invalid JSON shows clear error message
    const jsonInput = screen.getByLabelText(/自定义心法 JSON/);
    await user.type(jsonInput, "{{invalid-json");
    await user.click(screen.getByRole("button", { name: /导入心法/ }));
    expect(await screen.findByText(/JSON 语法解析失败/)).toBeInTheDocument();

    // Import valid custom principle JSON succeeds and appears in browser
    const validCustomJson = JSON.stringify({
      principles: [
        {
          id: "CUSTOM-01",
          title: "Prefer vertical slices",
          title_zh: "按垂直切片小步交付",
          core_idea: "每次只打通一个最小端到端闭环。",
          rewrite_rule: "拆分为可独立验收的最小闭环步骤。",
          trigger_scenarios: ["feature"],
          source_type: "blog",
          source_name: "Team Playbook",
          source_date: "2026-02-01",
          source_url: "https://example.com/vertical-slices",
          quote: "Ship vertical slices.",
          quote_zh: "交付垂直切片。",
        },
      ],
    });
    await user.clear(jsonInput);
    await user.click(jsonInput);
    await user.paste(validCustomJson);
    await user.click(screen.getByRole("button", { name: /导入心法/ }));

    expect(await screen.findByText(/已成功导入 1 条/)).toBeInTheDocument();
    expect(await screen.findByText("按垂直切片小步交付")).toBeInTheDocument();
  });

  it("Slice 5: settings overlay configures API presets, local CLI, language mode, hotkey, pin toggle, credit footer; and errors show readable Chinese copy with retry & settings CTAs", async () => {
    const user = userEvent.setup();
    const setAlwaysOnTop = vi.fn().mockResolvedValue(undefined);
    const bridge: WindowBridge = {
      ...noopWindowBridge,
      setAlwaysOnTop,
    };

    const gateway = new MockBackendGateway({
      delayMs: 0,
      settings: {
        active_provider: "api",
        api_preset: "deepseek",
        api_key: "sk-bad-key",
        language_mode: "auto",
        hotkey: "Alt+Space",
        pinned: false,
      },
      providers: [
        { id: "api", label: "OpenAI 兼容 API", available: true, detail: "已配置 deepseek" },
        { id: "codex-cli", label: "Codex CLI", available: true, detail: "检测到 codex.cmd" },
        { id: "agy-cli", label: "AGY CLI", available: true, detail: "检测到 agy.exe" },
        { id: "claude-cli", label: "Claude CLI", available: false, detail: "未检测到 claude" },
      ],
      simulatedError: {
        code: "AUTH_FAILED",
        message: "API Key 认证失败（401），请检查 DeepSeek Key 是否有效。",
      },
    });

    const saveSpy = vi.spyOn(gateway, "saveSettings");

    render(<App gateway={gateway} windowBridge={bridge} />);

    // Trigger AUTH_FAILED error
    const input = await screen.findByPlaceholderText("再来一句...");
    await user.type(input, "重构权限校验{Enter}");

    expect(await screen.findByRole("alert")).toHaveTextContent(/认证失败|API Key/);
    expect(screen.getByRole("button", { name: /重试/ })).toBeInTheDocument();

    // Click 前往设置 CTA from error banner
    await user.click(screen.getByRole("button", { name: /前往设置/ }));

    // Verify footer credit in settings overlay
    expect(
      await screen.findByText("九维图灵出品 · 思想源自 Lauren Tan (@poteto)"),
    ).toBeInTheDocument();

    // Switch API preset to SiliconFlow and verify base URL auto-fills
    const presetSelect = screen.getByLabelText(/API 预设/);
    await user.selectOptions(presetSelect, "siliconflow");
    expect(screen.getByLabelText(/Base URL/)).toHaveValue("https://api.siliconflow.cn/v1");

    // Switch active provider to detected local CLI (codex-cli), language to en, hotkey, pin on
    await user.click(screen.getByRole("radio", { name: /Codex CLI/ }));
    await user.selectOptions(screen.getByLabelText(/输出语言/), "en");
    const hotkeyInput = screen.getByLabelText(/全局快捷键/);
    await user.clear(hotkeyInput);
    await user.type(hotkeyInput, "Ctrl+Shift+P");
    await user.click(screen.getByRole("checkbox", { name: /钉住/ }));

    await user.click(screen.getByRole("button", { name: /保存设置/ }));

    await waitFor(() => {
      expect(saveSpy).toHaveBeenCalledWith(
        expect.objectContaining({
          active_provider: "codex-cli",
          api_preset: "siliconflow",
          language_mode: "en",
          hotkey: "Ctrl+Shift+P",
          pinned: true,
        }),
      );
    });
    expect(setAlwaysOnTop).toHaveBeenCalledWith(true);

    // Clear simulated error -> test CLI_TIMEOUT then retry to success
    gateway.setSimulatedError({
      code: "CLI_TIMEOUT",
      message: "本地 CLI 执行超时（45s），请重试或切换 API 通道。",
    });
    await user.click(screen.getByRole("button", { name: /打开设置/ })); // close settings
    await user.click(screen.getByRole("button", { name: /重试/ }));
    expect(await screen.findByRole("alert")).toHaveTextContent(/超时/);

    // Now succeed on retry (with updated codex-cli & en language mode!)
    gateway.setSimulatedError(null);
    await user.click(screen.getByRole("button", { name: /重试/ }));
    expect(
      await screen.findByText(/Eliminate the root cause behind "重构权限校验"/),
    ).toBeInTheDocument();
    expect(gateway.rewriteCalls[gateway.rewriteCalls.length - 1]).toMatchObject({
      provider_id: "codex-cli",
      language_mode: "en",
    });
  });

  it("Slice 6 (Integration): auto-selects first available local CLI on first launch when API is unconfigured", async () => {
    const user = userEvent.setup();
    const gateway = new MockBackendGateway({
      delayMs: 0,
      settings: {
        active_provider: "api",
        api_preset: "deepseek",
        api_key: "",
      },
      providers: [
        { id: "api", label: "OpenAI 兼容 API", available: false, detail: "尚未配置 API Key" },
        { id: "codex-cli", label: "Codex CLI", available: true, detail: "D:\\Codedev\\npm-global\\codex.cmd" },
        { id: "agy-cli", label: "AGY CLI", available: true, detail: "C:\\Users\\Zane\\AppData\\Local\\agy\\bin\\agy.exe" },
        { id: "claude-cli", label: "Claude CLI", available: false, detail: "未检测到 claude" },
      ],
    });

    render(<App gateway={gateway} windowBridge={noopWindowBridge} />);

    // Wait for bootstrap to complete, then type and submit immediately without touching Settings
    const input = await screen.findByPlaceholderText("再来一句...");
    await waitFor(() => {
      expect(screen.queryByRole("button", { name: /去配置/i })).not.toBeInTheDocument();
    });

    await user.type(input, "优化首页渲染性能{Enter}");

    await waitFor(() => {
      expect(gateway.rewriteCalls).toHaveLength(1);
    });
    expect(gateway.rewriteCalls[0]).toMatchObject({
      raw_prompt: "优化首页渲染性能",
      provider_id: "codex-cli",
    });
  });
});
