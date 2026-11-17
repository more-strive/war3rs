
void FUN_6f3ccd30(void)

{
  undefined4 *in_ECX;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 uStack_8;
  
  uStack_8 = 0xffffffff;
  puStack_c = &LAB_6f8e3078;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f3cac90(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  in_ECX[0x1b] = 0;
  in_ECX[0x1c] = 0;
  in_ECX[0x1d] = 0;
  in_ECX[0x1e] = 0;
  in_ECX[0x1f] = 0;
  in_ECX[0x20] = 0;
  *in_ECX = CBuff::vftable;
  in_ECX[0x22] = 0;
  in_ECX[0x23] = 0;
  in_ECX[0x24] = 0;
  in_ECX[0x26] = 0;
  in_ECX[0x25] = 0;
  in_ECX[0x21] = CAgentTimerExtended::vftable;
  in_ECX[0x28] = FloatMini::vftable;
  in_ECX[0x29] = DAT_6fbb81d4;
  in_ECX[0x2a] = FloatMini::vftable;
  in_ECX[0x2b] = DAT_6fbb81d4;
  in_ECX[0x2c] = 0;
  in_ECX[0x2d] = 0;
  in_ECX[0x2e] = 0;
  in_ECX[0x2f] = FloatMini::vftable;
  in_ECX[0x30] = DAT_6fbb81d4;
  in_ECX[0x31] = FloatMini::vftable;
  in_ECX[0x32] = DAT_6fbb81d4;
  ExceptionList = local_10;
  return;
}

