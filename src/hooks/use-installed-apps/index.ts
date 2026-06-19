import { useCallback, useEffect, useState } from 'react';
import { Message } from '@arco-design/web-react';
import { listInstalledApps } from '../../api/tauri';
import type { InstalledApp } from '../../types';

export function useInstalledApps() {
  const [installedApps, setInstalledApps] = useState<InstalledApp[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const nextInstalledApps = await listInstalledApps();
      setInstalledApps(nextInstalledApps);
    } catch (error) {
      Message.error(`读取已安装 APP 失败：${String(error)}`);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return {
    installedApps,
    loading,
    refresh,
  };
}
