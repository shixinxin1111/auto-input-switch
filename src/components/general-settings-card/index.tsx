import { Card, Space, Switch, Typography } from "@arco-design/web-react";

interface GeneralSettingsCardProps {
  autostartEnabled: boolean;
  autostartLoading: boolean;
  onAutostartChange: (enabled: boolean) => void;
}

export function GeneralSettingsCard({
  autostartEnabled,
  autostartLoading,
  onAutostartChange,
}: GeneralSettingsCardProps) {
  return (
    <Card className="panel-card" bordered={false}>
      <Space direction="vertical" size={4} style={{ width: "100%" }}>
        <Space
          align="center"
          style={{ justifyContent: "space-between", width: "100%" }}
        >
          <div>
            <Typography.Text bold>开机自动启动</Typography.Text>
          </div>
          <Switch
            size="small"
            checked={autostartEnabled}
            loading={autostartLoading}
            checkedText="开启"
            uncheckedText="关闭"
            onChange={onAutostartChange}
          />
        </Space>
        <Typography.Text type="secondary">
          登录系统后自动在菜单栏运行
        </Typography.Text>
      </Space>
    </Card>
  );
}
