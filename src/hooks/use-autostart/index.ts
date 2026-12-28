import { useCallback, useEffect, useState } from "react";
import { Message } from "@arco-design/web-react";
import {
  disable,
  enable,
  isEnabled,
} from "@tauri-apps/plugin-autostart";

export function useAutostart() {
  const [enabled, setEnabled] = useState(false);
  const [loading, setLoading] = useState(true);
  const [updating, setUpdating] = useState(false);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      setEnabled(await isEnabled());
    } catch (error) {
      Message.error(`读取开机启动状态失败：${String(error)}`);
    } finally {
      setLoading(false);
    }
  }, []);

  const update = useCallback(async (nextEnabled: boolean) => {
    setUpdating(true);
    try {
      await (nextEnabled ? enable() : disable());
      const actualEnabled = await isEnabled();
      setEnabled(actualEnabled);

      if (actualEnabled !== nextEnabled) {
        throw new Error("系统未能更新登录项");
      }

      Message.success(nextEnabled ? "已开启开机自动启动" : "已关闭开机自动启动");
    } catch (error) {
      Message.error(`更新开机启动失败：${String(error)}`);
    } finally {
      setUpdating(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return {
    enabled,
    loading,
    updating,
    refresh,
    update,
  };
}
