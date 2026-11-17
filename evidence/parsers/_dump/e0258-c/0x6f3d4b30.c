
void FUN_6f3d4b30(byte param_1)

{
  int in_ECX;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8e4a7e;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_8 = 0;
  FUN_6f042e10(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  local_8 = 2;
  FUN_6f042e10();
  local_8 = CONCAT31(local_8._1_3_,1);
  FUN_6f042e10();
  local_8 = 0xffffffff;
  FUN_6f3cfce0();
  if (((param_1 & 1) != 0) && (in_ECX != 0)) {
    Ordinal_403();
  }
  ExceptionList = local_10;
  return;
}

