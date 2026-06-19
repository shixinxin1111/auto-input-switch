import { useCallback, useEffect, useState } from 'react';
import { Message } from '@arco-design/web-react';
import { getConfig, saveConfig } from '../../api/tauri';
import type { AppConfig } from '../../types';

export function useAppConfig() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const nextConfig = await getConfig();
      setConfig(nextConfig);
    } catch (error) {
      Message.error(`读取配置失败：${String(error)}`);
    } finally {
      setLoading(false);
    }
  }, []);

  const persist = useCallback(async (nextConfig: AppConfig) => {
    setSaving(true);
    try {
      await saveConfig(nextConfig);
      setConfig(nextConfig);
      Message.success('配置已保存');
    } catch (error) {
      Message.error(`保存配置失败：${String(error)}`);
    } finally {
      setSaving(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return {
    config,
    loading,
    saving,
    refresh,
    persist,
  };
}
