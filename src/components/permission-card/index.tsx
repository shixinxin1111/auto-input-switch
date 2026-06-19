import { Button, Card, Space, Tag, Typography } from "@arco-design/web-react";
import {
  IconRefresh,
  IconSettings,
  IconSync,
} from "@arco-design/web-react/icon";
import type { AccessibilityStatus } from "../../types";

interface PermissionCardProps {
  status: AccessibilityStatus | null;
  loading: boolean;
  resetting: boolean;
  onRefresh: () => void;
  onOpenSettings: () => void;
  onResetPermission: () => void;
}

export function PermissionCard({
  status,
  loading,
  resetting,
  onRefresh,
  onOpenSettings,
  onResetPermission,
}: PermissionCardProps) {
  const trusted = Boolean(status?.trusted);

  return (
    <Card className="panel-card" bordered={false}>
      <Space direction="vertical" size={8} style={{ width: "100%" }}>
        <Space
          align="center"
          style={{ justifyContent: "space-between", width: "100%" }}
        >
          <div>
            <Typography.Text bold>辅助功能权限</Typography.Text>
          </div>
          <Tag color={trusted ? "green" : "orangered"}>
            {trusted ? "已开启" : "未开启"}
          </Tag>
        </Space>

        {!trusted && (
          <Typography.Text type="secondary">
            授权后点击刷新状态。若重装后状态不更新，点重新授权会自动清掉旧授权并重新打开系统设置。
          </Typography.Text>
        )}

        <Space>
          <Button
            size="small"
            icon={<IconRefresh />}
            loading={loading}
            onClick={onRefresh}
          >
            刷新状态
          </Button>
          {!trusted && (
            <Button
              size="small"
              type="primary"
              icon={<IconSettings />}
              onClick={onOpenSettings}
            >
              打开系统设置
            </Button>
          )}
          {!trusted && (
            <Button
              size="small"
              icon={<IconSync />}
              loading={resetting}
              onClick={onResetPermission}
            >
              重新授权
            </Button>
          )}
        </Space>
      </Space>
    </Card>
  );
}
