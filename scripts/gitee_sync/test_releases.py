"""离线验证发行说明同步，禁止发送真实请求。"""

import json
import os
import unittest
from unittest.mock import Mock, patch

import releases


TAG = 'console-studio-v490'
LOCAL = f'https://gitee.com/{releases.GITEE}/releases/download/{TAG}/console.zip'
SOURCE = f'https://github.com/{releases.GITHUB}/releases/download/{TAG}/R4.img.xz'


def release(**overrides):
    return dict({
        'id': 8, 'tag_name': TAG, 'name': '中控 V490', 'published_at': '2027-01-01',
        'body': '下载与安装\r\n在本页底部的 **Assets** 中按需下载。\r\n[网盘](https://pan.baidu.com/s/share?pwd=k9wc)',
        'prerelease': False, 'draft': False,
        'assets': [{'state': 'uploaded', 'browser_download_url': SOURCE}],
    }, **overrides)


@patch.dict(os.environ, {'RELEASE_TAG': TAG, 'GITEE_TOKEN': 'fake-pat', 'GITHUB_TOKEN': 'fake-gh'})
class ReleaseTests(unittest.TestCase):
    def setUp(self):
        connection = patch('releases.http.client.HTTPSConnection')
        self.http = connection.start()
        self.addCleanup(connection.stop)

    def test_latest_leaves_existing_notes_intact(self):
        os.environ['RELEASE_TAG'] = ''
        with patch('releases.api', side_effect=[release(), release(body='国内下载')]) as api:
            self.assertIn('保留原说明', releases.sync())
            self.assertEqual(api.call_args_list[0].args, ('github', '/latest'))
            self.assertEqual(api.call_count, 2)

    def test_create_then_repeat(self):
        src = release()
        saved = release(body=releases.notes_for_gitee(src, {}))
        with patch('releases.api', side_effect=[src, None, None, saved, src, saved]) as api:
            releases.sync()
            self.assertIn('没有变化', releases.sync())
            post = api.call_args_list[2]
            self.assertEqual(post.args, ('gitee', ''))
            self.assertEqual(post.kwargs['method'], 'POST')
            self.assertEqual(post.kwargs['data']['target_commitish'], 'main')
            self.assertNotIn('assets', post.kwargs['data'])
            self.assertEqual(api.call_count, 6)

    def test_edit_keeps_download_links_and_target(self):
        src = release()
        old = release(body=f'[下载]({LOCAL})\n旧网盘 6zyp', target_commitish='historic')
        saved = release(body=releases.notes_for_gitee(src, old))
        with patch('releases.api', side_effect=[src, old, None, saved, src, saved]) as api:
            releases.sync()
            self.assertIn('没有变化', releases.sync())
            edit = api.call_args_list[2]
            self.assertEqual(edit.args, ('gitee', '/8'))
            self.assertEqual(edit.kwargs['method'], 'PATCH')
            fields = edit.kwargs['data']
            self.assertEqual(set(fields), {'tag_name', 'name', 'body'})
            self.assertEqual(fields['tag_name'], TAG)
            self.assertEqual(fields['body'].count(LOCAL), 1)
            self.assertIn(SOURCE, fields['body'])
            self.assertIn('k9wc', fields['body'])
            self.assertNotIn('6zyp', fields['body'])
            self.assertNotIn('**Assets**', fields['body'])

    def test_skip_non_public_and_untranslated(self):
        for options in ({'prerelease': True}, {'draft': True}, {'published_at': None}):
            with patch('releases.api', return_value=release(**options)) as api:
                self.assertIn('跳过', releases.sync())
                self.assertEqual(api.call_count, 1)
        with patch('releases.api', side_effect=[release(body='New version'), None]) as api:
            self.assertIn('找不到中文说明', releases.sync())
            self.assertEqual(api.call_count, 2)

    def test_preview_never_updates_a_release(self):
        with patch.dict(os.environ, {"DRY_RUN": "true"}):
            for target in (None, release(body="国内版说明")):
                with patch("releases.api", side_effect=[release(), target]) as api:
                    self.assertIn("只读预览", releases.sync())
                    self.assertEqual(api.call_count, 2)
                    self.assertTrue(all("method" not in call.kwargs for call in api.call_args_list))

    def test_chinese_only(self):
        notes = '中文 | [English](en) | [Русский](ru)\n# 更新说明\n启用 AI。\n## English\nNew features\n## Русский\nОбновление'
        self.assertEqual(releases.chinese_notes(notes), '# 更新说明\n启用 AI。')

    def test_no_token_and_no_redirect(self):
        with patch.dict(os.environ, {'GITEE_TOKEN': ''}):
            self.assertIn('未配置', releases.sync())
            self.http.assert_not_called()
        denied = Mock(status=307)
        denied.read.return_value = b'fake-pat'
        self.http.return_value.getresponse.return_value = denied
        with self.assertRaisesRegex(RuntimeError, '307') as err:
            releases.api('gitee', '/8', method='PATCH', data={'body': '更新'})
        self.assertNotIn('fake-pat', str(err.exception))
        self.http.assert_called_once()
        call = self.http.return_value.request.call_args
        self.assertNotIn('fake-pat', call.args[1])
        self.assertEqual(json.loads(call.kwargs['body']), {'body': '更新'})
        self.assertEqual(call.kwargs['headers']['Authorization'], 'token fake-pat')


if __name__ == '__main__':
    unittest.main()
