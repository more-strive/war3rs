
int FUN_6f3df8d0(int param_1)

{
  int iVar1;
  int *in_ECX;
  
  if ((param_1 == 0xd0032) || (param_1 == 0xd0033)) {
    return 0;
  }
  if (param_1 == 0xd0035) {
    iVar1 = (**(code **)(*in_ECX + 0x308))();
    return (-(uint)(iVar1 != 0) & 0xffffff23) + 0xdd;
  }
  if (param_1 == 0xd0036) {
    iVar1 = (**(code **)(*in_ECX + 0x30c))();
    return (-(uint)(iVar1 != 0) & 0xffffff23) + 0xdd;
  }
  return 0xdd;
}

