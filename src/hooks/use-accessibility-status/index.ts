import { useCallback, useEffect, useState } from "react";
import { Message } from "@arco-design/web-react";
import {
  getAccessibilityStatus,
  openAccessibilitySettings,
  resetAccessibilityPermission,
} from "../../api/tauri";
import type { AccessibilityStatus } from "../../types";

export function useAccessibilityStatus() {
  const [status, setStatus] = useState<AccessibilityStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [resetting, setResetting] = useState(false);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const nextStatus = await getAccessibilityStatus();
      setStatus(nextStatus);
    } catch (error) {
      Message.error(`读取辅助功能权限失败：${String(error)}`);
    } finally {
      setLoading(false);
    }
  }, []);

  const openSettings = useCallback(async () => {
    try {
      await openAccessibilitySettings();
      Message.info(
        "请在系统设置中允许本 APP 使用辅助功能权限，授权后可点击刷新状态",
      );
    } catch (error) {
      Message.error(`打开系统设置失败：${String(error)}`);
    }
  }, []);

  const resetPermission = useCallback(async () => {
    setResetting(true);
    try {
      await resetAccessibilityPermission();
      Message.info("已重置旧授权，请在系统设置中重新允许本 APP");
      await refresh();
    } catch (error) {
      Message.error(`重置辅助功能权限失败：${String(error)}`);
    } finally {
      setResetting(false);
    }
  }, [refresh]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    if (status?.trusted) {
      return undefined;
    }

    const timer = window.setInterval(() => {
      void refresh();
    }, 2000);

    return () => window.clearInterval(timer);
  }, [refresh, status?.trusted]);

  return {
    status,
    loading,
    resetting,
    refresh,
    openSettings,
    resetPermission,
  };
}
