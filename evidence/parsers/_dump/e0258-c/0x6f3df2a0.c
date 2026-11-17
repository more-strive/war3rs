
int FUN_6f3df2a0(int param_1,undefined4 param_2)

{
  int iVar1;
  
  if (((param_1 != 0xd0003) && (param_1 != 0xd0002)) && (param_1 != 0xd0032)) {
    return 0xdd;
  }
  iVar1 = FUN_6f3df040(param_2);
  if ((param_1 == 0xd0032) && (iVar1 == 0xdd)) {
    iVar1 = 0x26;
  }
  return iVar1;
}

