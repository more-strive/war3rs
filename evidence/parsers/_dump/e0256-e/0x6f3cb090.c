
void FUN_6f3cb090(void)

{
  undefined4 *in_ECX;
  
  FUN_6f3cac90();
  *in_ECX = CAbilityBaseBuild::vftable;
  in_ECX[0x1b] = FloatMini::vftable;
  in_ECX[0x1c] = DAT_6fbb81d4;
  in_ECX[0x1d] = FloatMini::vftable;
  in_ECX[0x1e] = DAT_6fbb81d4;
  in_ECX[0x20] = 0;
  in_ECX[0x21] = 0xffffffff;
  in_ECX[0x22] = 0xffffffff;
  in_ECX[0x1f] = Float::vftable;
  in_ECX[0x23] = 0;
  in_ECX[0x24] = 0;
  return;
}

