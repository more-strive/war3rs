
void FUN_6f6b2dd0(int param_1,int *param_2)

{
  int *piVar1;
  uint uVar2;
  undefined8 *puVar3;
  undefined4 uVar4;
  undefined4 *puVar5;
  int iVar6;
  int *in_ECX;
  float10 fVar7;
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
  FUN_6f6b12e0();
  piVar1 = param_2;
  FUN_6f6b8b20(param_2);
  uVar2 = (**(code **)(*piVar1 + 0xb8))();
  local_18 = 0;
  local_20 = 0;
  if (param_1 == 0) {
    puVar3 = (undefined8 *)(**(code **)(*in_ECX + 0xa0))(&local_2c);
  }
  else {
    puVar3 = (undefined8 *)FUN_6f66edb0(&local_2c);
  }
  local_20 = *puVar3;
  local_18 = *(undefined4 *)(puVar3 + 1);
  puVar5 = &local_2c;
  (**(code **)(*piVar1 + 0xb8))(puVar5);
  FUN_6f03b720(puVar5);
  local_14 = local_2c;
  local_10 = local_28;
  local_c = (float)local_24;
  local_24 = 0;
  fVar7 = (float10)(**(code **)(*piVar1 + 0xe4))(&local_2c,0xffffffff,0,0);
  local_c = (float)fVar7;
  uVar4 = (**(code **)(*piVar1 + 0x118))(&param_2);
  puVar5 = (undefined4 *)FUN_6f0529d0(uVar4);
  local_c = (float)*puVar5;
  iVar6 = FUN_6f773bb0();
  FUN_6f6b6700(&local_18,&local_14,-(uint)(iVar6 != 0) & uVar2);
  return;
}

