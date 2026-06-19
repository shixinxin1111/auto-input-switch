import { Button, Layout, Message, Spin, Typography } from '@arco-design/web-react';
import { IconRefresh } from '@arco-design/web-react/icon';
import { AppRuleTable } from '../components/app-rule-table';
import { GlobalRuleCard } from '../components/global-rule-card';
import { PermissionCard } from '../components/permission-card';
import { useAccessibilityStatus } from '../hooks/use-accessibility-status';
import { useAppConfig } from '../hooks/use-app-config';
import { useInstalledApps } from '../hooks/use-installed-apps';
import { useInputSources } from '../hooks/use-input-sources';
import styles from './index.module.less';

export function App() {
  const { config, loading: configLoading, saving, refresh: refreshConfig, persist } = useAppConfig();
  const {
    inputSources,
    loading: inputSourceLoading,
    refresh: refreshInputSources,
  } = useInputSources();
  const {
    status,
    loading: permissionLoading,
    refresh: refreshPermission,
    openSettings,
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
      <Layout.Sider className={styles.sider} width={224}>
        <div className={styles.logoBox}>
          <div className={styles.logo}>⌘</div>
          <Typography.Title heading={5}>自动切换输入法</Typography.Title>
          <Typography.Text type="secondary">Tauri 最小功能版</Typography.Text>
        </div>

        <div className={styles.sideHint}>
          <Typography.Text type="secondary">
            当前策略会在 APP 激活、鼠标离开密码框、焦点变化时尝试恢复指定输入法。
          </Typography.Text>
        </div>
      </Layout.Sider>

      <Layout.Content className={styles.content}>
        <div className={styles.header}>
          <div>
            <Typography.Title heading={4}>自定义规则</Typography.Title>
            <Typography.Text type="secondary">
              给所有 APP 统一设置输入法，或为特殊 APP 单独固定输入法。
            </Typography.Text>
          </div>
          <Button icon={<IconRefresh />} loading={saving} onClick={handleRefreshAll}>
            刷新
          </Button>
        </div>

        <div className={styles.grid}>
          <PermissionCard
            status={status}
            loading={permissionLoading}
            onRefresh={refreshPermission}
            onOpenSettings={openSettings}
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
