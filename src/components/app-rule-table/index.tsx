import { useMemo, useState } from "react";
import {
  Button,
  Card,
  Empty,
  Modal,
  Popconfirm,
  Select,
  Space,
  Table,
  Typography,
} from "@arco-design/web-react";
import { IconDelete, IconPlus } from "@arco-design/web-react/icon";
import type { TableColumnProps } from "@arco-design/web-react";
import type {
  AppConfig,
  AppRule,
  InputSource,
  InstalledApp,
} from "../../types";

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
  const [pickerVisible, setPickerVisible] = useState(false);
  const [selectedBundleId, setSelectedBundleId] = useState<string>();

  const installedAppMap = useMemo(
    () => new Map(installedApps.map((app) => [app.bundleId, app])),
    [installedApps],
  );
  const selectedRules = useMemo(
    () =>
      config.appRules
        .filter((rule) => rule.enabled)
        .map((rule) => {
          const installedApp = installedAppMap.get(rule.bundleId);
          return {
            ...rule,
            appName: installedApp?.appName || rule.appName,
          };
        }),
    [config.appRules, installedAppMap],
  );
  const selectableApps = useMemo(() => {
    const selectedBundleIds = new Set(
      config.appRules.map((rule) => rule.bundleId),
    );
    return installedApps.filter((app) => !selectedBundleIds.has(app.bundleId));
  }, [config.appRules, installedApps]);

  const setAppInputSource = (rule: AppRule, inputSourceId?: string) => {
    const remainingRules = config.appRules.filter(
      (item) => item.bundleId !== rule.bundleId,
    );

    if (!inputSourceId) {
      onChange({ ...config, appRules: remainingRules });
      return;
    }

    const nextRule: AppRule = {
      ...rule,
      inputSourceId,
      enabled: true,
    };
    onChange({ ...config, appRules: [...remainingRules, nextRule] });
  };

  const addSelectedApp = () => {
    const selectedApp = selectableApps.find(
      (app) => app.bundleId === selectedBundleId,
    );
    if (!selectedApp) {
      return;
    }

    const fallbackInputSourceId =
      config.defaultInputSourceId || inputSources[0]?.id;
    if (!fallbackInputSourceId) {
      return;
    }

    onChange({
      ...config,
      appRules: [
        ...config.appRules,
        {
          bundleId: selectedApp.bundleId,
          appName: selectedApp.appName,
          inputSourceId: fallbackInputSourceId,
          enabled: true,
        },
      ],
    });
    setPickerVisible(false);
    setSelectedBundleId(undefined);
  };

  const removeRule = (rule: AppRule) => {
    onChange({
      ...config,
      appRules: config.appRules.filter(
        (item) => item.bundleId !== rule.bundleId,
      ),
    });
  };

  const columns: TableColumnProps<AppRule>[] = [
    {
      title: "应用程序",
      dataIndex: "appName",
      render: (_, record) => (
        <Space size={10}>
          <div className="app-name-icon">{record.appName.slice(0, 1)}</div>
          <Typography.Text bold>{record.appName}</Typography.Text>
        </Space>
      ),
    },
    {
      title: "固定输入法",
      dataIndex: "inputSourceId",
      width: 280,
      render: (_, record) => (
        <Select
          size="small"
          value={record.inputSourceId}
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
    {
      title: "",
      width: 56,
      render: (_, record) => (
        <Popconfirm title="删除这条 APP 规则？" onOk={() => removeRule(record)}>
          <Button
            size="mini"
            status="danger"
            type="text"
            icon={<IconDelete />}
          />
        </Popconfirm>
      ),
    },
  ];

  return (
    <Card className="panel-card" bordered={false}>
      <Space direction="vertical" size={8} style={{ width: "100%" }}>
        <Space
          align="center"
          style={{ justifyContent: "space-between", width: "100%" }}
        >
          <div>
            <Typography.Text bold>APP 固定输入法</Typography.Text>
          </div>
          <Button
            type="primary"
            size="small"
            icon={<IconPlus />}
            disabled={!inputSources.length}
            onClick={() => setPickerVisible(true)}
          >
            添加 APP
          </Button>
        </Space>

        <Table
          className="compact-table"
          rowKey="bundleId"
          columns={columns}
          data={selectedRules}
          loading={installedAppsLoading}
          pagination={false}
          noDataElement={<Empty description="还没有单独指定的 APP" />}
        />
      </Space>

      <Modal
        title="添加 APP"
        visible={pickerVisible}
        okText="添加"
        cancelText="取消"
        unmountOnExit
        okButtonProps={{ disabled: !selectedBundleId }}
        onOk={addSelectedApp}
        onCancel={() => {
          setPickerVisible(false);
          setSelectedBundleId(undefined);
        }}
      >
        <Select
          size="small"
          showSearch
          loading={installedAppsLoading}
          placeholder="搜索已安装 APP"
          value={selectedBundleId}
          onChange={setSelectedBundleId}
          filterOption={(inputValue, option) => {
            const optionProps = option as { props?: { children?: string } };
            return String(optionProps.props?.children || "")
              .toLowerCase()
              .includes(inputValue.toLowerCase());
          }}
        >
          {selectableApps.map((app) => (
            <Select.Option key={app.bundleId} value={app.bundleId}>
              {app.appName}
            </Select.Option>
          ))}
        </Select>
      </Modal>
    </Card>
  );
}
