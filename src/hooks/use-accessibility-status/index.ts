import { useCallback, useEffect, useState } from 'react';
import { Message } from '@arco-design/web-react';
import { getAccessibilityStatus, openAccessibilitySettings } from '../../api/tauri';
import type { AccessibilityStatus } from '../../types';

export function useAccessibilityStatus() {
  const [status, setStatus] = useState<AccessibilityStatus | null>(null);
  const [loading, setLoading] = useState(true);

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
      Message.info('请在系统设置中允许本 APP 使用辅助功能权限');
    } catch (error) {
      Message.error(`打开系统设置失败：${String(error)}`);
    }
  }, []);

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
    refresh,
    openSettings,
  };
}
