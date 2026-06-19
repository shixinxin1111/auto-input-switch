import { Button, Card, Space, Tag, Typography } from '@arco-design/web-react';
import { IconRefresh, IconSettings } from '@arco-design/web-react/icon';
import type { AccessibilityStatus } from '../../types';

interface PermissionCardProps {
  status: AccessibilityStatus | null;
  loading: boolean;
  onRefresh: () => void;
  onOpenSettings: () => void;
}

export function PermissionCard({
  status,
  loading,
  onRefresh,
  onOpenSettings,
}: PermissionCardProps) {
  const trusted = Boolean(status?.trusted);

  return (
    <Card className="panel-card" bordered={false}>
      <Space direction="vertical" size={10} style={{ width: '100%' }}>
        <Space align="center" style={{ justifyContent: 'space-between', width: '100%' }}>
          <div>
            <Typography.Title heading={6}>辅助功能权限</Typography.Title>
          </div>
          <Tag color={trusted ? 'green' : 'orangered'}>
            {trusted ? '已开启' : '未开启'}
          </Tag>
        </Space>

        {!trusted && (
          <Typography.Text type="secondary">
            授权后请完全退出并重新打开。仍不生效时删除旧授权项后重新添加当前 APP。
          </Typography.Text>
        )}

        <Space>
          <Button icon={<IconRefresh />} loading={loading} onClick={onRefresh}>
            刷新状态
          </Button>
          {!trusted && (
            <Button type="primary" icon={<IconSettings />} onClick={onOpenSettings}>
              打开系统设置
            </Button>
          )}
        </Space>
      </Space>
    </Card>
  );
}
