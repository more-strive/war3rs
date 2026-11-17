
void FUN_6f6b2c70(int param_1,int *param_2)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  undefined8 *puVar4;
  undefined4 uVar5;
  undefined4 *puVar6;
  int *in_ECX;
  int iVar7;
  float10 fVar8;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined8 local_20;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  float local_c;
  
  FUN_6f6b1280();
  FUN_6f6b8a40(param_1);
  piVar1 = param_2;
  if (param_2 != (int *)0x0) {
    iVar2 = FUN_6f037350();
    if (iVar2 != 0) {
      iVar7 = 0;
      if (*(int *)(iVar2 + 0xc) == 0x2b61676c) {
        iVar7 = iVar2;
      }
      if (iVar7 != 0) {
        in_ECX[0x25] = *(int *)(iVar7 + 0x14);
        in_ECX[0x26] = *(int *)(iVar7 + 0x18);
        goto LAB_6f6b2cd9;
      }
    }
  }
  in_ECX[0x26] = -1;
  in_ECX[0x25] = -1;
LAB_6f6b2cd9:
  uVar3 = (**(code **)(*piVar1 + 0xb8))();
  local_18 = 0;
  local_20 = 0;
  if (param_1 == 0) {
    puVar4 = (undefined8 *)(**(code **)(*in_ECX + 0xa0))(&local_2c);
  }
  else {
    puVar4 = (undefined8 *)FUN_6f66edb0(&local_2c);
  }
  local_20 = *puVar4;
  local_18 = *(undefined4 *)(puVar4 + 1);
  puVar6 = &local_2c;
  (**(code **)(*piVar1 + 0xb8))(puVar6);
  FUN_6f03b720(puVar6);
  local_14 = local_2c;
  local_10 = local_28;
  local_c = (float)local_24;
  local_24 = 0;
  fVar8 = (float10)(**(code **)(*piVar1 + 0xe4))(&local_2c,0xffffffff,0,0);
  local_c = (float)fVar8;
  uVar5 = (**(code **)(*piVar1 + 0x118))(&param_2);
  puVar6 = (undefined4 *)FUN_6f0529d0(uVar5);
  local_c = (float)*puVar6;
  iVar2 = FUN_6f773bb0();
  FUN_6f6b6700(&local_18,&local_14,-(uint)(iVar2 != 0) & uVar3);
  return;
}

