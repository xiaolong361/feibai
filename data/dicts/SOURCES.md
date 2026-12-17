# 词库来源说明

`feibai.base.dict.yaml` 由以下 MIT 开源项目数据生成：

| 来源 | License | 用途 |
|------|---------|------|
| [jieba](https://github.com/fxsjy/jieba) | MIT | 词条 + 词频 (35万条) |
| [pinyin-data](https://github.com/mozillazg/pinyin-data) | MIT | 汉字→拼音映射 |
| [pypinyin](https://github.com/mozillazg/python-pinyin) | MIT | 多音字消歧 |

所有来源均为 MIT 协议，feibai 词库以 MIT 协议分发，无 GPL/CC BY-SA 污染。

上述说明仅适用于中文基础词库。`feibai.ja.dict.tsv` 从
[Mozc 开源词典](https://github.com/google/mozc/tree/a8e9db8d507b46a852ae043b49594e2d2b12a259/src/data/dictionary_oss)
生成：保留读音、词和最低词成本，并去除重复项。其来源许可包含 BSD、IPAdic/NAIST
及公有领域条款，并非 MIT；完整版权和许可声明见 [MOZC-LICENSE.txt](MOZC-LICENSE.txt)。
生成工具 `tools/build_japanese_dict.py` 接收上述版本的 `dictionary_oss` 目录和输出路径。
