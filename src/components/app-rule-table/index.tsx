import { Card, Select, Space, Table, Typography } from '@arco-design/web-react';
import type { TableColumnProps } from '@arco-design/web-react';
import type { AppConfig, AppRule, InputSource, InstalledApp } from '../../types';

interface AppRuleTableProps {
  config: AppConfig;
  installedApps: InstalledApp[];
  installedAppsLoading: boolean;
  inputSources: InputSource[];
  onChange: (nextConfig: AppConfig) => void;
}

export function AppRuleTable({
  config,
  installedApps,
  installedAppsLoading,
  inputSources,
  onChange,
}: AppRuleTableProps) {
  const ruleMap = new Map(config.appRules.map((rule) => [rule.bundleId, rule]));

  const setAppInputSource = (app: InstalledApp, inputSourceId?: string) => {
    const remainingRules = config.appRules.filter((rule) => rule.bundleId !== app.bundleId);

    if (!inputSourceId) {
      onChange({ ...config, appRules: remainingRules });
      return;
    }

    const nextRule: AppRule = {
      bundleId: app.bundleId,
      appName: app.appName,
      inputSourceId,
      enabled: true,
    };
    onChange({ ...config, appRules: [...remainingRules, nextRule] });
  };

  const columns: TableColumnProps<InstalledApp>[] = [
    {
      title: '应用程序',
      dataIndex: 'appName',
      render: (_, record) => (
        <Space size={10}>
          <div className="app-name-icon">{record.appName.slice(0, 1)}</div>
          <Typography.Text bold>{record.appName}</Typography.Text>
        </Space>
      ),
    },
    {
      title: '固定输入法',
      dataIndex: 'inputSourceId',
      width: 280,
      render: (_, record) => (
        <Select
          allowClear
          placeholder="跟随全局规则"
          value={ruleMap.get(record.bundleId)?.inputSourceId}
          onChange={(inputSourceId) => setAppInputSource(record, inputSourceId)}
        >
          {inputSources.map((source) => (
            <Select.Option key={source.id} value={source.id}>
              {source.name}
            </Select.Option>
          ))}
        </Select>
      ),
    },
  ];

  return (
    <Card className="panel-card" bordered={false}>
      <Space direction="vertical" size={16} style={{ width: '100%' }}>
        <Space align="center" style={{ justifyContent: 'space-between', width: '100%' }}>
          <div>
            <Typography.Title heading={6}>APP 固定输入法</Typography.Title>
            <Typography.Text type="secondary">
              未选择时使用全局规则；全局也未设置时不处理。
            </Typography.Text>
          </div>
        </Space>

        <Table
          rowKey="bundleId"
          columns={columns}
          data={installedApps}
          loading={installedAppsLoading}
          pagination={{ pageSize: 12, sizeCanChange: true }}
          noDataElement="未找到已安装 APP"
        />
      </Space>
    </Card>
  );
}
