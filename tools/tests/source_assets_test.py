"""Small synthetic tests for source-only bootstrap guards; never regenerate artwork."""
import hashlib
import importlib.util
import json
import sys
from pathlib import Path
import subprocess
import tempfile
import unittest
ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('source_assets', ROOT / 'tools/ci_source_assets.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)

class Guards(unittest.TestCase):
    def test_sheet_rehearsal_checks_fallbacks_without_rewriting_provenance(self):
        from unittest.mock import patch
        from PIL import Image
        sys.path.insert(0, str(ROOT / 'tools/art'))
        self.addCleanup(sys.path.pop, 0)
        import provenance
        import rehearsal_png
        import replacement_policy
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'test.png'
            name = 'godot/assets/items/test.png'
            image = Image.new('RGBA', (8, 4), (31, 40, 50, 0))
            image.save(path, compress_level=0)
            data = path.read_bytes()
            rows = {name: {'path': name, 'sha256': hashlib.sha256(data).hexdigest()}}
            pixels = {name: rehearsal_png.pixel_hash(data)}
            image.save(path, compress_level=9)
            with patch.object(replacement_policy, 'load', return_value=rows), \
                 patch.object(replacement_policy, 'safe_file', return_value=path), \
                 patch.object(rehearsal_png, 'references', return_value=pixels), \
                 patch.object(provenance, '_write') as write:
                for kind in ('animals', 'people'):
                    provenance.refresh_folder(kind, str, rehearsal=True)
                    with self.assertRaisesRegex(ValueError, 'replacement asset drift'):
                        provenance.refresh_folder(kind, str)
                with self.assertRaisesRegex(ValueError, 'protected provenance folder'):
                    provenance.refresh_folder('items', str, rehearsal=True)
                image.putpixel((0, 0), (32, 40, 50, 0))
                image.save(path)
                with self.assertRaisesRegex(ValueError, 'replacement asset drift'):
                    provenance.refresh_folder('people', str, rehearsal=True)
                write.assert_not_called()

    def test_rehearsal_allows_encoder_drift_only(self):
        from PIL import Image
        sys.path.insert(0, str(ROOT / 'tools/art'))
        self.addCleanup(sys.path.pop, 0)
        import rehearsal_png
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            name = "godot/assets/test.png"
            p = root / name
            p.parent.mkdir(parents=True)
            image = Image.new("RGBA", (8, 4), (34, 45, 56, 255))
            image.save(p, compress_level=0)
            encoded = p.read_bytes()
            rows = [{"path": name, "sha256": hashlib.sha256(encoded).hexdigest()}]
            pixels = {name: rehearsal_png.pixel_hash(encoded)}
            image.save(p, compress_level=9)
            self.assertNotEqual(encoded, p.read_bytes())
            m.verify_outputs(root, rows, pixels)
            with self.assertRaises(ValueError):
                m.verify_outputs(root, rows)
            with self.assertRaises(ValueError):
                m.verify_outputs(root, rows, {})
            image.transpose(Image.Transpose.ROTATE_90).save(p)
            with self.assertRaises(ValueError):
                m.verify_outputs(root, rows, pixels)
            for changed in [(35, 45, 56, 255), (34, 45, 56, 254)]:
                image.putpixel((0, 0), changed)
                image.save(p)
                with self.assertRaises(ValueError):
                    m.verify_outputs(root, rows, pixels)


    def test_missing_changed_and_linked_input_fail(self):
        with tempfile.TemporaryDirectory() as d:
            r = Path(d);p = r/'input';row = {'path':'input','sha256':hashlib.sha256(b'toy').hexdigest()}
            with self.assertRaises(ValueError):m.verify_rows(r,[row])
            p.write_bytes(b'toy');m.verify_rows(r,[row]);p.write_bytes(b'changed')
            with self.assertRaises(ValueError):m.verify_rows(r,[row])
            p.unlink();p.symlink_to(r/'absent')
            with self.assertRaises(ValueError):m.verify_rows(r,[row])
    def test_output_completeness_and_hash_fail_closed(self):
        with tempfile.TemporaryDirectory() as d:
            r=Path(d);p=r/'godot/assets/toy.png';p.parent.mkdir(parents=True)
            rows=[{'path':'godot/assets/toy.png','sha256':hashlib.sha256(b'toy').hexdigest()}]
            with self.assertRaises(ValueError):m.verify_outputs(r,rows)
            p.write_bytes(b'toy');m.verify_outputs(r,rows)
            extra=p.with_name('extra.ogg');extra.write_bytes(b'unexpected')
            with self.assertRaises(ValueError):m.verify_outputs(r,rows)
            extra.unlink();p.write_bytes(b'changed')
            with self.assertRaises(ValueError):m.verify_outputs(r,rows)
    def test_invalid_manifests_fail(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'manifest.json'
            for rows in ([],[{'path':'../escape','sha256':'0'*64}],
                         [{'path':'same','sha256':'0'*64}]*2):
                p.write_text(json.dumps(rows))
                with self.assertRaises(ValueError):m.load_rows(p)
    def test_hashed_inputs_stay_lf_when_windows_conversion_is_enabled(self):
        # The hashes in ci-inputs.json cover bytes, not Git's normalized index. Reproduce
        # a Windows checkout with conversion enabled and include a control outside the
        # pinned trees so the fixture proves that conversion really was active.
        with tempfile.TemporaryDirectory() as d:
            r=Path(d)
            subprocess.run(['git','init','--quiet'],cwd=r,check=True)
            (r/'.gitattributes').write_bytes(
                (ROOT/'.gitattributes').read_bytes().replace(b'\r\n',b'\n'))
            paths=['tools/art/recipe.py','data/peoples/species/human.toml','control.txt']
            original=b'first\nsecond\n'
            for name in paths:
                p=r/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(original)
            subprocess.run(['git','add','--','.'],cwd=r,check=True)
            subprocess.run(['git','-c','user.name=Asset Guard','-c',
                            'user.email=asset-guard@example.invalid','commit',
                            '--quiet','-m','line-ending fixture'],cwd=r,check=True)
            for name in paths:(r/name).unlink()
            subprocess.run(['git','-c','core.autocrlf=true','checkout','--','.'],
                           cwd=r,check=True)
            for name in paths[:2]:
                self.assertEqual((r/name).read_bytes(),original,name)
            self.assertEqual((r/'control.txt').read_bytes(),original.replace(b'\n',b'\r\n'))

class CommittedContent(unittest.TestCase):
    def test_media_unknown_binary_and_links_rejected(self):
        spec=importlib.util.spec_from_file_location('source_only',ROOT/'tools/check_source_only.py')
        checker=importlib.util.module_from_spec(spec);spec.loader.exec_module(checker)
        self.assertTrue(checker.allowed('README.md','100644',b'text'))
        for path,mode,data in [('toy.png','100644',b'text'),('unknown.bin','100644',b'\x00\xff'),('link','120000',b'target')]:
            self.assertFalse(checker.allowed(path,mode,data))
        for path in checker.FIXTURES:
            self.assertFalse(checker.allowed(path,'100644',b'changed fixture'))

if __name__=='__main__':unittest.main(verbosity=2)
