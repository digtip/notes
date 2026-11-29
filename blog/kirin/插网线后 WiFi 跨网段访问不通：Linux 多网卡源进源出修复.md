---
title: "插网线后 WiFi 跨网段访问不通：Linux 多网卡源进源出修复"
date: 2026-11-27
tags: [Linux, 银河麒麟, 多网卡, WiFi, 策略路由, NetworkManager]
description: 同时连接有线和 WiFi 后，其他网段设备访问本机 WiFi 地址上的服务突然超时，拔网线又恢复。本文用路由模拟和 TCP 连接状态定位不对称回程，通过源地址策略路由修复，并用 NetworkManager dispatcher 在重启、重连和 DHCP 换网段后自动维持规则。
status: published
original: "https://gitee.com/digtip/notes/blob/main/blog/kirin/%E6%8F%92%E7%BD%91%E7%BA%BF%E5%90%8E%20WiFi%20%E8%B7%A8%E7%BD%91%E6%AE%B5%E8%AE%BF%E9%97%AE%E4%B8%8D%E9%80%9A%EF%BC%9ALinux%20%E5%A4%9A%E7%BD%91%E5%8D%A1%E6%BA%90%E8%BF%9B%E6%BA%90%E5%87%BA%E4%BF%AE%E5%A4%8D.md"
cover: "../../assets/linux-wifi-policy-routing-cover.png"
---

# 插网线后 WiFi 跨网段访问不通：Linux 多网卡源进源出修复

> [!tip] 三分钟版
> - **典型现象**：有线、WiFi 同时在线时，其他网段的设备访问本机 WiFi 地址上的服务超时；拔掉网线立刻恢复。
> - **关键判断**：连接稳定停在 `SYN-RECV`，说明请求到了本机，但回包没能按原路返回。
> - **一条确诊命令**：`ip route get <对端地址> from <本机WiFi地址>`，看回程是否被有线网卡抢走。
> - **修复思路**：给 WiFi 地址单独建一张路由表，用 `ip rule from ...` 让它的应答仍从 WiFi 网关返回，不改变本机默认出站。
> - **持久化**：用 NetworkManager dispatcher 动态读取当前 WiFi 地址和网关，在连接变化后自动重建规则。
> - **边界**：如果对端请求根本没有到达本机，或者规则正确但仍间歇失败，应继续查企业无线、准入或 AP/AC，不要反复修改服务器。

## 一、问题：插上网线，WiFi 服务就访问不了

本机同时连接有线网络和办公 WiFi，一个 HTTP 服务监听在 `0.0.0.0:8765`，健康检查路径为 `/health`。

现象非常稳定：

- 只连接 WiFi 时，手机和同事电脑都能访问 `http://<本机WiFi地址>:8765/health`；
- 插上有线网线后，同样的请求开始超时；
- 再拔掉网线，访问又立即恢复；
- 本机有线网络仍要保留，不能用“长期拔网线”当最终方案。

第一眼很容易怀疑防火墙、服务监听或无线隔离，但这次真正的问题是：**请求从 WiFi 进来，应答却被 Linux 主路由表送去了有线网络。**

实测环境为银河麒麟 V11 ARM64，网络由 NetworkManager 管理。方法本身适用于使用 `ip rule` 和 NetworkManager 的其他 Linux 桌面或服务器。

> [!note]
> 为保护真实网络信息，本文统一使用 RFC 5737 文档保留地址：`192.0.2.0/24`、`198.51.100.0/24`、`203.0.113.0/24`。实际操作时必须替换成本机和对端的真实地址。网卡名 `wlp2s0`、`eno4` 也只是示例。

## 二、先纠正前提：同一个 WiFi 名称，不等于同一个子网

企业无线经常按楼层、区域或业务划分 VLAN。即使设备连接的是同一个 SSID，也可能拿到不同网段的地址。

本文使用下面的示例拓扑：

| 设备 | 示例地址 | 说明 |
|---|---|---|
| 本机 WiFi `wlp2s0` | `192.0.2.10/24` | 服务地址，网关 `192.0.2.1` |
| 手机 A | `198.51.100.20` | 与本机 WiFi 不在同一个三层子网 |
| 同事电脑 B | `198.51.100.30` | 需要经过无线网关访问本机 |
| 本机有线 `eno4` | `203.0.113.10/32` | 有独立网关或准入环境 |

因此，这不是“同子网二层直连”问题，而是**跨网段入站后的回程选路问题**。

开始排查前，先分别确认双方地址，而不是只看 WiFi 名称：

```bash
ip -4 addr show
ip route show
ip rule show
```

如果对端无法提供地址，至少要在本机连接状态中确认它的真实来源 IP。

## 三、根因：Linux 默认按目标地址选路，不记得请求从哪块网卡进来

插上网线后，主路由表类似这样：

```text
default via 203.0.113.1 dev eno4   proto static metric 100
default via 192.0.2.1   dev wlp2s0 proto dhcp   metric 600
```

两条默认路由同时存在，有线优先级更高。

手机访问本机 WiFi 地址时，过程变成：

1. 手机发出 TCP `SYN`，经无线网关转发到本机 `wlp2s0`；
2. 本机正常收到请求，目的地址确实是本机 WiFi 地址，服务也在监听；
3. 本机回复 `SYN+ACK` 时查询主路由表；对端不是本机直连网段，只能走默认路由；
4. 有线的 `metric 100` 胜出，回包从 `eno4` 发出，并选用有线源地址；
5. 对端期待的是它所连接的 WiFi 地址的应答，路径或源地址不一致，握手无法完成；
6. 服务端最终留下 `SYN-RECV`，等待永远到不了的最后一个 `ACK`。

这就是典型的**不对称路由**。

```text
手机 → 无线网关 → 本机 WiFi       请求方向正常
手机 ← 无线网关 ← 本机 WiFi       期望的应答路径
手机 ✕       有线网络 ← 本机有线   实际被抢走的回程
```

普通的主路由表只回答“到这个目标地址该走哪里”，不会自动回答“这个连接从哪块网卡进来，所以应该从哪里回去”。要让两者关联起来，需要**基于源地址的策略路由**，也常叫“源进源出”。

## 四、确诊：先看回程选路，再看 TCP 状态

### 4.1 用 `ip route get` 模拟应答

这是最关键的一条命令：

```bash
ip route get 198.51.100.20 from 192.0.2.10
```

故障时可能看到：

```text
198.51.100.20 via 203.0.113.1 dev eno4 src 203.0.113.10
```

含义很明确：即使指定本机 WiFi 地址作为源，回程仍被主路由表送到了有线网卡。

注意把两个地址都换掉：

- `198.51.100.20` → 对端手机或电脑的真实地址；
- `192.0.2.10` → 本机 WiFi 的真实地址。

### 4.2 用 `ss` 判断请求有没有到本机

让对端持续刷新健康检查，同时在本机观察服务端口：

```bash
watch -n 0.2 "ss -tna state all '( sport = :8765 )'"
```

不同现象对应不同方向：

| 本机现象 | 优先判断 |
|---|---|
| 大量连接稳定停在 `SYN-RECV` | `SYN` 已到，本机回程有问题；继续查策略路由 |
| 能看到 `ESTAB`、`FIN-WAIT`、`TIME-WAIT` | 曾经完成握手和数据传输，不要误判为服务完全不可达 |
| 完全没有对端地址的连接 | 请求可能根本没到本机；查 AP/AC 隔离、跨 VLAN 转发、准入或对端网络 |
| 本机 `ss` 正常，但仅某台终端失败 | 查该终端实际地址、关联的 AP、网络切换和 URL |

本次故障中，`rp_filter`、ARP 参数、服务监听、防火墙入站与回站规则均已检查，未发现能解释现象的丢包或拒绝。最关键的证据仍是：**有线抢走了回程。**

## 五、临时修复：给 WiFi 应答单独指定路由表

目标是：

- 源地址为本机 WiFi 地址的应答，走 WiFi 网关；
- 本机主动发起的其他流量，仍按主路由表走有线；
- 不修改有线、防火墙或服务配置。

下面用路由表 `1177` 和规则优先级 `1177` 作示例。选择前先检查本机是否已有相同编号：

```bash
ip rule show
ip route show table 1177
```

确认无冲突后执行：

```bash
sudo ip route replace default via 192.0.2.1 dev wlp2s0 table 1177
sudo ip rule add from 192.0.2.10/32 table 1177 priority 1177
```

立即验证：

```bash
# 应答应改走 WiFi
ip route get 198.51.100.20 from 192.0.2.10
# 期望包含：via 192.0.2.1 dev wlp2s0 ... table 1177

# 不带 WiFi 源地址的普通出站仍应使用主路由表
ip route get 198.51.100.200
# 按本文示例拓扑，期望仍走 eno4
```

再让对端访问：

```bash
curl --connect-timeout 5 http://192.0.2.10:8765/health
```

本次临时规则下发后，手机和同事电脑的跨网段访问立即恢复，本机连接从持续 `SYN-RECV` 变为正常的建立、传输和关闭状态；本机原有线出站不受影响。

> [!warning]
> 上述规则是临时配置，重启、WiFi 重连或 DHCP 换地址后可能失效。确认有效后再做持久化，不要一开始就直接安装开机脚本。

## 六、持久化：NetworkManager 自动读取地址和网关

固定写死 IP 有一个问题：DHCP 续租、切换区域或 WiFi 换网段后，旧规则会失效。

更稳妥的做法是安装 NetworkManager dispatcher 脚本，在 WiFi 的 `up`、`dhcp4-change`、`reapply` 事件中：

1. 读取当前 WiFi IPv4 地址；
2. 读取当前 WiFi 默认网关；
3. 清理本规则优先级的旧记录；
4. 重新下发路由和 `ip rule`；
5. 在 WiFi `down` 时清理。

### 6.1 脚本内容

保存为 `99-wifi-src-policy-route`：

```sh
#!/bin/sh
# 多网卡“源进源出”：WiFi 地址的应答从 WiFi 网关返回。
# 不影响主路由表的默认出站；DHCP 换地址后自动更新。
set -u
export PATH=/usr/sbin:/usr/bin:/sbin:/bin

# 按本机实际情况修改；编号不要与现有规则冲突。
IFACE_TARGET="wlp2s0"
TABLE="1177"
PREF="1177"
TAG="nm-dispatch-srcroute"

IFACE="${1:-}"
ACTION="${2:-}"

[ "$IFACE" = "$IFACE_TARGET" ] || exit 0
command -v ip >/dev/null 2>&1 || exit 0

log() {
    logger -t "$TAG" "$*" 2>/dev/null || true
}

current_src() {
    ip -4 -o addr show dev "$IFACE" scope global 2>/dev/null \
        | awk '{print $4}' | sed -n 's#/.*##p' | head -n1
}

current_gw() {
    ip -4 route show default dev "$IFACE" 2>/dev/null \
        | awk '/via/ {print $3; exit}'
}

add_rules() {
    src=$(current_src)
    gw=$(current_gw)
    if [ -z "${src:-}" ] || [ -z "${gw:-}" ]; then
        log "up: no IPv4 source/gateway on $IFACE, skip"
        exit 0
    fi

    # 清掉同一优先级下的旧地址规则，再幂等重建。
    while ip rule del priority "$PREF" >/dev/null 2>&1; do :; done
    ip route replace default via "$gw" dev "$IFACE" table "$TABLE"
    ip rule add from "$src/32" table "$TABLE" priority "$PREF"
    log "up: from $src -> default via $gw dev $IFACE table $TABLE"
}

del_rules() {
    while ip rule del priority "$PREF" >/dev/null 2>&1; do :; done
    ip route flush table "$TABLE" 2>/dev/null || true
    log "down: cleared priority $PREF and table $TABLE"
}

case "$ACTION" in
    up|dhcp4-change|reapply)
        add_rules
        ;;
    down|pre-down|vpn-down|vpn-pre-down)
        del_rules
        ;;
    *)
        exit 0
        ;;
esac

exit 0
```

### 6.2 安装与验证

假设脚本先保存在当前目录：

```bash
sudo install -o root -g root -m 0755 \
  99-wifi-src-policy-route \
  /etc/NetworkManager/dispatcher.d/99-wifi-src-policy-route
```

安装位置必须由 root 所有且仅 root 可写，因为 NetworkManager 会以系统权限调用它。

先手动模拟一次 `up` 事件：

```bash
sudo /etc/NetworkManager/dispatcher.d/99-wifi-src-policy-route wlp2s0 up

ip rule show
ip route show table 1177
journalctl -t nm-dispatch-srcroute -n 10 --no-pager
```

应看到与当前 WiFi 地址和网关一致的规则，而不是继续显示本文的示例 IP。

随后再验证：

1. 跨网段设备能访问服务；
2. 本机原有线出站仍正常；
3. WiFi 断开后规则被清理；
4. WiFi 重连后规则按新地址自动建立；
5. 重启后规则仍能恢复。

2026-10-13 的实测中，手机与电脑两个不同来源均恢复访问；随后重启也确认 dispatcher 能自动重建规则。

## 七、第二天仍有间歇失败：不要把另一个问题也算到策略路由头上

持久化后的另一次复核中，手机访问又出现过“有时通、有时不通”。但这次现象与前一天不同：

- `ip rule`、自定义路由表和 dispatcher 日志都正常；
- 多台终端都能留下成功握手及完整连接记录；
- 失败时常见的是连 `SYN` 都没有到达本机；
- 成败会在不同终端之间变化，也可能在零改动下自行恢复；
- 服务器到相关网关的连通性、无线信号、网卡错误计数和服务处理耗时均未显示异常。

这意味着：**策略路由修复仍然有效，但无线基础设施或跨 VLAN 转发还存在独立问题。**

排查过程中曾尝试通过重连服务器或终端 WiFi 来恢复，但受控拔插对照证明它不是可靠修复；相关自动重连脚本已卸载，只保留源进源出 dispatcher。也不能把“重连后恰好恢复”当成确定因果关系。

遇到这种第二阶段故障，应向无线网管提供这些事实：

- 同 SSID、跨 VLAN 的 TCP 握手间歇失败；
- 有时出现 `SYN-RECV`，有时 `SYN` 完全不到达服务器；
- 成功时存在完整连接，且服务器侧策略路由始终正确；
- 多终端表现不同，故障可能自行恢复；
- 请重点检查 AP/AC 转发、客户端隔离、漫游与接入策略。

此时继续修改服务器防火墙或路由，只会增加新的变量。

## 八、完全回滚

如果不再需要持久规则，先删除 dispatcher，再清理当前规则：

```bash
sudo rm -f /etc/NetworkManager/dispatcher.d/99-wifi-src-policy-route
sudo ip rule del priority 1177 2>/dev/null
sudo ip route flush table 1177 2>/dev/null
```

如果 `ip rule del` 提示规则不存在，说明已经清理，无需重复执行。

回滚只删除本文新增的 dispatcher、规则优先级和自定义路由表，不需要修改网卡、防火墙或服务。回滚后，多网卡环境可能恢复为原来的不对称回程状态。

## 九、适用范围与常见误区

### 1. 这套方案解决什么

解决“从 WiFi 入站、应答却被其他网卡按主路由表送走”的问题，尤其适合有线和 WiFi 必须同时在线的场景。

### 2. 它不负责什么

- 不负责让原本没到本机的请求穿过 AP 隔离或准入策略；
- 不负责企业无线的漫游、负载和控制器故障；
- 不是双网卡负载均衡或带宽叠加方案；
- 不改变本机普通出站使用的默认网络。

### 3. 为什么使用 `/32` 源地址规则

规则需要匹配“本机 WiFi 的这个地址”，而不是把整个 WiFi 网段的流量都引入自定义表。`/32` 能把影响范围限制到本机该地址。

### 4. 为什么要先检查编号冲突

`ip rule` 的优先级和自定义路由表编号都可能已被其他网络软件使用。直接照抄编号，可能覆盖或清理别人的规则。

### 5. 为什么不让脚本固定使用旧 IP

网络地址会随 DHCP 和区域变化。规则必须由当前网络状态生成，不能长期依赖一次排障时的地址快照。

## 十、推荐用法：交给 AI 协助实施

可以把本文交给正在目标电脑上工作的 AI 编程助手或终端智能体，再附上下面这段要求。重点是让它先核验，不要直接照抄示例地址：

```text
请协助我排查并修复 Linux 多网卡环境下的 WiFi 跨网段入站访问故障。

第一阶段只读，不做任何修改：
1. 查询系统版本、NetworkManager 状态、网卡名、IPv4 地址、主路由表和现有 ip rule。
2. 确认服务实际监听地址和端口，记录一个无法访问的对端真实 IP。
3. 使用 ip route get <对端IP> from <本机WiFi-IP> 检查回程是否走到其他网卡。
4. 使用 ss 观察服务端口，区分 SYN-RECV、完整连接和 SYN 完全不到达三种情况。
5. 检查计划使用的路由表编号和规则优先级是否已被占用。
6. 不要把文章中的文档保留 IP、wlp2s0、eno4 或 8765 当作我的真实配置。

只有确认“请求到达本机且回程走错网卡”后，才进入第二阶段：
1. 先备份当前 ip addr、ip route、ip rule 和相关 NetworkManager 配置输出。
2. 给出临时 ip rule / 自定义路由表命令，等待我确认后再执行。
3. 分别验证跨网段入站、本机原有线出站和其他网络功能。
4. 临时方案有效后，再安装 NetworkManager dispatcher；文件必须 root 所有、仅 root 可写。
5. 验证 WiFi down/up、DHCP 地址变化和重启后的规则重建，并提供完整回滚。
6. 任一步结果不符合预期立即停止，不要清空整张主路由表，不要修改无关防火墙或准入配置。

如果规则正确但故障仍间歇出现，或者 SYN 根本不到达本机：
停止修改服务器，整理时间、对端地址、TCP 状态和已排除项，交给无线网管检查 AP/AC 与跨 VLAN 转发。
```

## 写在最后

这次排障最有价值的不是记住某条 `ip rule`，而是把三个问题分开：

1. **同一个 SSID，不代表同一个三层子网。**
2. **`SYN-RECV` 说明请求到了但握手没完成，先检查回程选路。**
3. **策略路由修复有效，不代表网络里不会再有第二个故障。**

先用 `ip route get ... from ...` 看清回程，再用最小范围的源地址规则修复；验证有效后才持久化。至于请求根本不到达本机的情况，就不要在服务器上反复折腾了。

> **先确认请求到没到，再确认回包从哪走；先临时验证，再持久化。**

---

原文链接：<https://gitee.com/digtip/notes/blob/main/blog/kirin/%E6%8F%92%E7%BD%91%E7%BA%BF%E5%90%8E%20WiFi%20%E8%B7%A8%E7%BD%91%E6%AE%B5%E8%AE%BF%E9%97%AE%E4%B8%8D%E9%80%9A%EF%BC%9ALinux%20%E5%A4%9A%E7%BD%91%E5%8D%A1%E6%BA%90%E8%BF%9B%E6%BA%90%E5%87%BA%E4%BF%AE%E5%A4%8D.md>
