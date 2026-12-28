# ER6 独立签名更新通道

**仅电脑验证，未实车验证。** 更新器 v10 与 HiCar v35 通过不同公钥验签。此目录独立于仓库根目录的旧版 update.json，旧通道保留 v22。

- updater.json、updater.json.sig 与 updater-v10.sh 用于更新器自身升级（v10 在 ITEMS 中加入 media，可随应用包切换 /data/hellocar/media；updater-v9.sh 为上一版，保留作历史）。
- update.json 和 update.json.sig 用于应用升级。v35 附件见 [Gitee](https://gitee.com/lf5949/er6car/releases/tag/v35)。设备按清单从 Gitee 下载。v35 是安全降级版：生产默认禁用投屏（不启动视频/投屏音频、不接输入，保持原厂显示、音频与输入）；详见包内 README。
- v17 先经过固定的 v22 兼容构建，再迁移至 v23；v23 起由接收端空闲握手响应更新请求。旧服务在运行时可能需要等待下次启动。不要手动修改签名文件、换行符或压缩包内容。

**兼容性提示**　请核对 [v8 HTTPS 跳转修正版](../autoupdate/) 的校验值。旧版 v8 不会跟随 Gitee 的 302 跳转，无法通过签名通道自升级。
