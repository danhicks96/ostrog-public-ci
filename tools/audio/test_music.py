"""Score checks without rendering or a sound device. Run with python3 tools/audio/test_music.py."""
import unittest

import music


class AreaMusic(unittest.TestCase):
    def test_each_arrival_leaves_space_and_sings_the_same_contour(self):
        for cue in music.CUES:
            with self.subTest(cue=cue['name']):
                score = music.compose(cue)
                meter = score['meter']
                parts = score['parts']
                # Include the shortest waltz. For at least 90% of the five
                # second handoff the new lead and drum pattern have no attack.
                self.assertGreaterEqual(2 * meter * 60 / cue['bpm'], 4.5)
                for stem in ('melody', 'tension'):
                    self.assertTrue(all(e[0] >= 2 * meter for e in parts[stem]))
                for stem in ('drone', 'pad'):
                    self.assertTrue(any(e[0] == 0 for e in parts[stem]))
                notes = [e for e in parts['melody'] if e[0] < 4 * meter]
                self.assertEqual([e[0] - 2 * meter for e in notes],
                                 [0, 0.5, meter - 1, meter - 0.5, meter])
                key = score['scale']
                home = notes[0][2][0]
                self.assertEqual(home % 12, key.tonic % 12)
                self.assertEqual([e[2][0] - home for e in notes],
                                 [0, 7, key.iv[2], 2, 0])
                self.assertEqual(notes[0][4], {'day': cue['lead'], 'night': 'harp',
                                                'deep': 'glass'}[cue['time']])

    def test_the_reprise_resolves_and_leaves_the_loop_intact(self):
        for cue in music.CUES:
            with self.subTest(cue=cue['name']):
                score = music.compose(cue)
                m, unit = score['meter'], score['unit']
                notes = [n for n in score['melody'] if 24 * m <= n[0] < 26 * m]
                self.assertEqual(len(notes), 5)
                self.assertEqual([n[2] - notes[0][2] for n in notes[:-1]], [0, 4, 2, 1])
                root = score['roots'][int(notes[-1][0] // unit)]
                self.assertIn(notes[-1][2] % 7, music.chord_tones(root))
                self.assertLess(notes[-1][0] + notes[-1][1], 26 * m)
                self.assertEqual(score['total'], 32 * m)
                self.assertEqual(score['melody'][-1][-1], 'cad')


if __name__ == '__main__':
    unittest.main()
