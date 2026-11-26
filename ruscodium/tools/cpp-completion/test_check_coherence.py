import copy
import importlib.machinery
import importlib.util
import unittest
from pathlib import Path
HERE=Path(__file__).resolve().parent
loader=importlib.machinery.SourceFileLoader('completion_check',str(HERE/'check'))
spec=importlib.util.spec_from_loader(loader.name,loader);module=importlib.util.module_from_spec(spec);loader.exec_module(module)
class CoherenceTests(unittest.TestCase):
 def setUp(self):
  identity={'git_head':'abc','git_status':[],'files_sha256':{'ruscodium/src/lib.rs':'123'}}
  self.a={'source_identity_before':identity,'source_identity_after':copy.deepcopy(identity),'source_identity_unchanged':True,'native_revision':'abc','binaries_sha256':{'/smoke/ruscodium':'a','/smoke/cpp_inventory':'b'}}
  self.b=copy.deepcopy(self.a);self.b['binaries_sha256']={'/functional/ruscodium':'a','/functional/cpp_inventory':'b'}
 def test_matching_frozen_runs(self):module.verify_coherence(self.a,self.b,'abc')
 def test_different_binary_rejected(self):
  self.b['binaries_sha256']['/functional/ruscodium']='other'
  with self.assertRaises(ValueError):module.verify_coherence(self.a,self.b,'abc')
 def test_dirty_relevant_source_rejected(self):
  for report in (self.a,self.b):
   report['source_identity_before']['git_status']=[' M ruscodium/src/lib.rs'];report['source_identity_after']['git_status']=[' M ruscodium/src/lib.rs']
  with self.assertRaises(ValueError):module.verify_coherence(self.a,self.b,'abc')
 def test_different_commit_rejected(self):
  with self.assertRaises(ValueError):module.verify_coherence(self.a,self.b,'other')
 def test_drift_between_suites_rejected(self):
  self.b['source_identity_before']['files_sha256']['ruscodium/src/lib.rs']='different';self.b['source_identity_after']['files_sha256']['ruscodium/src/lib.rs']='different'
  with self.assertRaises(ValueError):module.verify_coherence(self.a,self.b,'abc')
if __name__=='__main__':unittest.main()
