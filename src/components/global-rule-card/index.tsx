import { Card, Select, Space, Switch, Typography } from '@arco-design/web-react';
import type { AppConfig, InputSource } from '../../types';

interface GlobalRuleCardProps {
  config: AppConfig;
  inputSources: InputSource[];
  inputSourceLoading: boolean;
  onChange: (nextConfig: AppConfig) => void;
}

export function GlobalRuleCard({
  config,
  inputSources,
  inputSourceLoading,
  onChange,
}: GlobalRuleCardProps) {
  return (
    <Card className="panel-card" bordered={false}>
      <Space direction="vertical" size={16} style={{ width: '100%' }}>
        <Space align="center" style={{ justifyContent: 'space-between', width: '100%' }}>
          <div>
            <Typography.Title heading={6}>全局规则</Typography.Title>
            <Typography.Text type="secondary">
              没有单独配置的 APP 会使用这里指定的输入法。
            </Typography.Text>
          </div>
          <Switch
            checked={config.enabled}
            checkedText="启用"
            uncheckedText="暂停"
            onChange={(enabled) => onChange({ ...config, enabled })}
          />
        </Space>

        <Select
          allowClear
          showSearch
          loading={inputSourceLoading}
          placeholder="选择默认输入法"
          value={config.defaultInputSourceId || undefined}
          onChange={(defaultInputSourceId) =>
            onChange({ ...config, defaultInputSourceId: defaultInputSourceId || null })
          }
        >
          {inputSources.map((source) => (
            <Select.Option key={source.id} value={source.id}>
              {source.name}
            </Select.Option>
          ))}
        </Select>
      </Space>
    </Card>
  );
}
