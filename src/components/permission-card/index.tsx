import { Alert, Button, Card, Space, Tag, Typography } from '@arco-design/web-react';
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
      <Space direction="vertical" size={12} style={{ width: '100%' }}>
        <Space align="center" style={{ justifyContent: 'space-between', width: '100%' }}>
          <div>
            <Typography.Title heading={6}>辅助功能权限</Typography.Title>
            <Typography.Text type="secondary">
              用于监听焦点变化和鼠标离开密码框后的恢复动作。
            </Typography.Text>
          </div>
          <Tag color={trusted ? 'green' : 'orangered'}>
            {trusted ? '已开启' : '未开启'}
          </Tag>
        </Space>

        <Alert
          type={trusted ? 'success' : 'warning'}
          content={status?.message || '正在读取权限状态...'}
        />

        {status?.executablePath && (
          <Typography.Text type="secondary" className="mono-text">
            当前授权目标：{status.appBundlePath || status.executablePath}
          </Typography.Text>
        )}

        {!trusted && (
          <Typography.Text type="secondary">
            如果系统设置里已经勾选但这里仍显示未开启，请先完全退出本 APP，再重新打开；仍不生效时删除旧授权项后重新添加上面的授权目标。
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
