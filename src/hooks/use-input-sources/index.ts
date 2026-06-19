import { useCallback, useEffect, useState } from 'react';
import { Message } from '@arco-design/web-react';
import { listInputSources } from '../../api/tauri';
import type { InputSource } from '../../types';

export function useInputSources() {
  const [inputSources, setInputSources] = useState<InputSource[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const nextInputSources = await listInputSources();
      setInputSources(nextInputSources);
    } catch (error) {
      Message.error(`读取输入法列表失败：${String(error)}`);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return {
    inputSources,
    loading,
    refresh,
  };
}
