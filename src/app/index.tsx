import { Button, Layout, Message, Spin, Typography } from '@arco-design/web-react';
import { IconRefresh } from '@arco-design/web-react/icon';
import { AppRuleTable } from '../components/app-rule-table';
import { GeneralSettingsCard } from '../components/general-settings-card';
import { GlobalRuleCard } from '../components/global-rule-card';
import { PermissionCard } from '../components/permission-card';
import { useAccessibilityStatus } from '../hooks/use-accessibility-status';
import { useAppConfig } from '../hooks/use-app-config';
import { useAutostart } from '../hooks/use-autostart';
import { useInstalledApps } from '../hooks/use-installed-apps';
import { useInputSources } from '../hooks/use-input-sources';
import styles from './index.module.less';

export function App() {
  const { config, loading: configLoading, saving, refresh: refreshConfig, persist } = useAppConfig();
  const {
    enabled: autostartEnabled,
    loading: autostartLoading,
    updating: autostartUpdating,
    refresh: refreshAutostart,
    update: updateAutostart,
  } = useAutostart();
  const {
    inputSources,
    loading: inputSourceLoading,
    refresh: refreshInputSources,
  } = useInputSources();
  const {
    status,
    loading: permissionLoading,
    resetting: permissionResetting,
    refresh: refreshPermission,
    openSettings,
    resetPermission,
  } = useAccessibilityStatus();
  const {
    installedApps,
    loading: installedAppsLoading,
    refresh: refreshInstalledApps,
  } = useInstalledApps();

  const handleRefreshAll = async () => {
    await Promise.all([
      refreshConfig(),
      refreshInputSources(),
      refreshPermission(),
      refreshInstalledApps(),
      refreshAutostart(),
    ]);
    Message.success('状态已刷新');
  };

  if (configLoading || !config) {
    return (
      <div className={styles.loading}>
        <Spin tip="正在加载配置..." />
      </div>
    );
  }

  return (
    <Layout className={styles.shell}>
      <Layout.Content className={styles.content}>
        <div className={styles.header}>
          <div>
            <Typography.Title heading={5}>自动切换输入法</Typography.Title>
          </div>
          <Button size="small" icon={<IconRefresh />} loading={saving} onClick={handleRefreshAll}>
            刷新
          </Button>
        </div>

        <div className={styles.grid}>
          <PermissionCard
            status={status}
            loading={permissionLoading}
            resetting={permissionResetting}
            onRefresh={refreshPermission}
            onOpenSettings={openSettings}
            onResetPermission={resetPermission}
          />
          <GeneralSettingsCard
            autostartEnabled={autostartEnabled}
            autostartLoading={autostartLoading || autostartUpdating}
            onAutostartChange={updateAutostart}
          />
          <GlobalRuleCard
            config={config}
            inputSources={inputSources}
            inputSourceLoading={inputSourceLoading}
            onChange={persist}
          />
          <AppRuleTable
            config={config}
            installedApps={installedApps}
            installedAppsLoading={installedAppsLoading}
            inputSources={inputSources}
            onChange={persist}
          />
        </div>
      </Layout.Content>
    </Layout>
  );
}
