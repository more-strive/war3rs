
void FUN_6f11dfc0(float *param_1)

{
  uint *puVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  int in_ECX;
  
  if (*(int *)(in_ECX + 0x1c) != 0) {
    puVar1 = (uint *)(*(int *)(in_ECX + 0x1c) + 0x10);
    *puVar1 = *puVar1 | 0x10000;
  }
  iVar2 = FUN_6f1064a0(in_ECX);
  param_1 = (float *)*param_1;
  if ((float)param_1 < DAT_6fb59394) {
    param_1 = (float *)DAT_6fb59394;
  }
  *(int *)(iVar2 + 0x50) = *(int *)(iVar2 + 0x50) + 1;
  uVar4 = *(undefined4 *)(iVar2 + 0x50);
  uVar3 = FUN_6f0529d0(&param_1);
  uVar4 = FUN_6f11e410(in_ECX,&stack0x00000008,param_1,uVar3,uVar4);
  *(undefined4 *)(in_ECX + 0x1c) = uVar4;
  return;
}

